import { NodeServices } from "@effect/platform-node";
import { Effect, Exit, FileSystem, Path } from "effect";
import { ChildProcess, ChildProcessSpawner } from "effect/process";
import { it } from "@effect/vitest";
import { expect } from "vitest";
import { Trait } from "traits";
import { TraitEvaluation } from "traits/TraitEvaluation";
import {
  assessmentExitCode,
  changedFiles,
  chunks,
  formatFinding,
  loadTraits,
  parseArgs,
  repositoryRoot,
  selectTraits,
} from "../tools/traits/review.ts";

it("accepts the default, working-tree and pinned selection modes", () => {
  const sha = "a".repeat(40);

  expect(parseArgs([])).toEqual({ base: "main" });
  expect(parseArgs(["--base", "origin/main"])).toEqual({ base: "origin/main" });
  expect(parseArgs(["--base", sha, "--commit", sha])).toEqual({ base: sha, commit: sha });
  expect(() => parseArgs(["--base", "main", "--commit", sha])).toThrow();
});

it("fails review on an inconclusive assessment and reports the chunk range", () => {
  const source = globalThis.Array.from({ length: 205 }, (_, i) => `line ${i + 1}`).join("\n");
  const parts = chunks({ path: "src/example.ts", source });
  const second = parts[1];

  expect(parts).toHaveLength(2);
  expect(second).toBeDefined();

  if (second === undefined) return;

  const trait = Trait.Trait.make({
    name: Trait.TraitName.make("test-rule"),
    subject: "Code",
    requirement: "Be correct",
    purpose: "Correctness",
  });

  const evaluation = TraitEvaluation.make({
    trait,
    source: second,
    assessment: {
      classification: "inconclusive",
      probabilities: { compliant: 0, violation: 0, "not-applicable": 0, inconclusive: 1 },
    },
  });

  expect(assessmentExitCode([evaluation])).toBe(1);
  expect(assessmentExitCode([])).toBe(0);
  expect(formatFinding(evaluation)).toBe("src/example.ts: lines 201–205: inconclusive: test-rule");
});

it.effect("loads our checked-in traits", () =>
  Effect.gen(function* () {
    const traits = yield* loadTraits(".");
    const names = traits.map((trait) => trait.name);

    expect(names).toContain("avoid-nested-ternaries");
    expect(names).toContain("represent-outcomes-as-algebraic-values");
    expect(names).toContain("test-effects-with-effect-vitest");

    const rust = yield* selectTraits({ path: "crates/greeting/src/lib.rs", source: "" }, traits);
    const typescript = yield* selectTraits({ path: "tools/traits/cli.ts", source: "" }, traits);

    expect(rust.map((trait) => trait.name)).toEqual(
      names.filter((name) => name.startsWith("rust-")),
    );
    expect(rust.map((trait) => trait.name)).toContain("rust-use-module-directories");
    expect(typescript.some((trait) => trait.name.startsWith("rust-"))).toBe(false);
  }),
);

it.effect("selects untracked working files and reads pinned files from their commit", () =>
  Effect.gen(function* () {
    const fs = yield* FileSystem.FileSystem;
    const path = yield* Path.Path;
    const spawner = yield* ChildProcessSpawner.ChildProcessSpawner;
    const root = yield* fs.makeTempDirectoryScoped({ prefix: "traits-git-" });

    const git = (...args: ReadonlyArray<string>) => {
      const command = ChildProcess.make("git", ["-C", root, ...args]);

      return spawner.string(command).pipe(Effect.map((output) => output.trim()));
    };

    yield* git("init", "-q");
    yield* git("config", "user.email", "test@example.invalid");
    yield* git("config", "user.name", "Test");
    yield* fs.makeDirectory(path.join(root, "src"));

    const nestedRoot = yield* repositoryRoot(path.join(root, "src"));
    const actualRoot = yield* fs.realPath(root);
    expect(nestedRoot).toBe(actualRoot);

    yield* fs.writeFileString(path.join(root, "src", "example.ts"), "base");
    yield* git("add", ".");
    yield* git("commit", "-qm", "base");
    const base = yield* git("rev-parse", "HEAD");

    yield* fs.writeFileString(path.join(root, "src", "example.ts"), "pinned");
    const reviewer = "tools/traits/review.ts";
    const workspace = "packages/core/src/index.ts";
    const library = "crates/example/src/lib.rs";
    const buildScript = "crates/example/build.rs";

    for (const file of [
      reviewer,
      workspace,
      library,
      buildScript,
      "crates/example/Cargo.toml",
      "tools/other.ts",
      "tools/traits/note.md",
    ]) {
      yield* fs.makeDirectory(path.dirname(path.join(root, file)), { recursive: true });
      yield* fs.writeFileString(path.join(root, file), "pinned");
    }

    yield* git("add", ".");
    yield* git("commit", "-qm", "change");
    const commit = yield* git("rev-parse", "HEAD");

    const integration = "crates/example/tests/public.rs";
    yield* fs.makeDirectory(path.dirname(path.join(root, integration)));
    yield* fs.writeFileString(path.join(root, integration), "untracked");
    yield* fs.writeFileString(path.join(root, library), "working");
    yield* fs.writeFileString(path.join(root, reviewer), "working");
    yield* fs.writeFileString(path.join(root, "tools/traits/new.ts"), "untracked");
    yield* fs.writeFileString(path.join(root, "src", "example.ts"), "working");
    yield* fs.writeFileString(path.join(root, "src", "new.ts"), "untracked");
    yield* fs.writeFileString(path.join(root, ".gitignore"), "src/ignored.ts\n");
    yield* fs.writeFileString(path.join(root, "src", "ignored.ts"), "ignored");

    const pinned = yield* changedFiles({ base, commit }, [], true, root);
    expect(pinned).toEqual([
      { path: buildScript, source: "pinned" },
      { path: library, source: "pinned" },
      { path: workspace, source: "pinned" },
      { path: "src/example.ts", source: "pinned" },
      { path: reviewer, source: "pinned" },
    ]);

    const working = yield* changedFiles(
      { base },
      ["src/new.ts", "tools/traits/*.ts", "crates/**/*.rs"],
      true,
      root,
    );

    expect(working).toEqual([
      { path: workspace, source: "pinned" },
      { path: "src/example.ts", source: "working" },
    ]);

    const all = yield* changedFiles({ base }, [], true, root);
    expect(all).toEqual([
      { path: buildScript, source: "pinned" },
      { path: library, source: "working" },
      { path: integration, source: "untracked" },
      { path: workspace, source: "pinned" },
      { path: "src/example.ts", source: "working" },
      { path: "src/new.ts", source: "untracked" },
      { path: "tools/traits/new.ts", source: "untracked" },
      { path: reviewer, source: "working" },
    ]);

    const includingIgnored = yield* changedFiles({ base }, [], false, root);
    expect(includingIgnored.map((file) => file.path)).toContain("src/ignored.ts");

    const outside = yield* fs.makeTempFileScoped({ prefix: "traits-outside-" });
    yield* fs.symlink(outside, path.join(root, "src", "escape.ts"));

    const escaped = yield* changedFiles({ base }, [], true, root).pipe(Effect.exit);
    expect(Exit.isFailure(escaped)).toBe(true);

    yield* git("add", "src/escape.ts");
    yield* git("commit", "-qm", "symlink");
    const symlinkCommit = yield* git("rev-parse", "HEAD");

    const pinnedSymlink = yield* changedFiles({ base, commit: symlinkCommit }, [], true, root).pipe(
      Effect.exit,
    );

    expect(Exit.isFailure(pinnedSymlink)).toBe(true);
  }).pipe(Effect.provide(NodeServices.layer)),
);

it.effect("rejects file directives without exception approval", () =>
  Effect.gen(function* () {
    const trait = Trait.Trait.make({
      name: Trait.TraitName.make("test-rule"),
      subject: "Code",
      requirement: "Be correct",
      purpose: "Correctness",
    });

    const source = [
      "// traits-ignore-file test-rule: fixture",
      ...globalThis.Array.from({ length: 220 }, () => "code"),
    ].join("\n");

    const file = { path: "test/example.test.ts", source };
    expect(chunks(file)).toHaveLength(2);

    const result = yield* selectTraits(file, [trait]).pipe(Effect.exit);
    expect(Exit.isFailure(result)).toBe(true);
  }),
);

const makeTrait = (name: string) =>
  Trait.Trait.make({
    name: Trait.TraitName.make(name),
    subject: "Code",
    requirement: "Correct",
    purpose: "Quality",
  });

it.effect("never mixes Rust and TypeScript traits or silently skips an uncovered file", () =>
  Effect.gen(function* () {
    const rust = makeTrait("rust-fixture");
    const typescript = makeTrait("fixture");
    const traits = [rust, typescript];
    const library = { path: "crates/demo/src/lib.rs", source: "" };
    const reviewer = { path: "tools/traits/review.ts", source: "" };

    const forLibrary = yield* selectTraits(library, traits);
    const forReviewer = yield* selectTraits(reviewer, traits);
    expect(forLibrary).toEqual([rust]);
    expect(forReviewer).toEqual([typescript]);

    const missing = yield* selectTraits(library, [typescript]).pipe(Effect.flip);
    expect(missing.message).toContain(library.path);
    const empty = yield* selectTraits(reviewer, []).pipe(Effect.flip);
    expect(empty.message).toContain(reviewer.path);
  }),
);

it.effect("routes legacy policies by source, test and spec path", () =>
  Effect.gen(function* () {
    const traits = [
      makeTrait("bound-and-filter-retries"),
      makeTrait("test-observable-behavior"),
      makeTrait("another-trait"),
    ];

    const source = yield* selectTraits({ path: "src/example.ts", source: "" }, traits);
    expect(source.map((trait) => trait.name)).toEqual([
      "bound-and-filter-retries",
      "another-trait",
    ]);

    for (const path of [
      "test/example.ts",
      "src/example.test.ts",
      "apps/demo/src/example.spec.ts",
    ]) {
      const selected = yield* selectTraits({ path, source: "" }, traits);
      expect(selected.map((trait) => trait.name)).toEqual([
        "test-observable-behavior",
        "another-trait",
      ]);
    }
  }),
);
