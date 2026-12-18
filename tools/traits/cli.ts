import { Console, Effect, Layer, Schema, Semaphore } from "effect";
import { FetchHttpClient } from "effect/http";
import { TraitsConfig } from "traits";
import { TraitsContext } from "traits/TraitsContext";
import * as TraitEvaluation from "traits/TraitEvaluation";
import config from "../../traits.ts";
import {
  ReviewInputError,
  assessmentExitCode,
  changedFiles,
  formatFinding,
  loadTraits,
  parseArgs,
  reviewFile,
  repositoryRoot,
  selectTraits,
} from "./review.ts";

const program = Effect.gen(function* () {
  const args = yield* Effect.try({
    try: () => parseArgs(process.argv.slice(2)),
    catch: (cause) => new ReviewInputError({ message: "Invalid arguments", cause }),
  });

  if (args === "help") {
    yield* Console.log("Usage: review:traits [--base <ref> [--commit <sha>] | --help]");

    return 0;
  }

  const settings = yield* Schema.decodeEffect(TraitsConfig)(config);
  const root = yield* repositoryRoot(process.cwd());
  const files = yield* changedFiles(args, settings.excludes, settings.excludeGitignored, root);
  const traits = yield* loadTraits(root);

  if (files.length === 0) {
    yield* Console.log("No files selected; no assessment performed.");

    return 0;
  }

  // Check every file's coverage before sending any source to the provider.
  const reviews = yield* Effect.forEach(files, (file) =>
    selectTraits(file, traits).pipe(Effect.map((active) => reviewFile(file, active))),
  );

  const semaphore = yield* Semaphore.make(
    settings.decisionConcurrency === "unbounded"
      ? globalThis.Number.MAX_SAFE_INTEGER
      : settings.decisionConcurrency,
  );

  const fileSemaphore = yield* Semaphore.make(
    settings.fileReadConcurrency === "unbounded"
      ? globalThis.Number.MAX_SAFE_INTEGER
      : settings.fileReadConcurrency,
  );

  const context = TraitsContext.of({
    configRoot: root,
    config: settings,
    excludes: settings.excludes,
    asDecision: semaphore.withPermits(1),
    asFileRead: fileSemaphore.withPermits(1),
  });

  const reviewed = yield* Effect.all(reviews, { concurrency: "unbounded" }).pipe(
    Effect.provideService(TraitsContext, context),
    Effect.provide(config.layerDecisionModel.pipe(Layer.provide(FetchHttpClient.layer))),
  );

  const results = reviewed.flat();

  if (results.length === 0) {
    return yield* new ReviewInputError({ message: "Selected files produced no assessments." });
  }

  const findings = results.filter(TraitEvaluation.requiresReview);
  yield* Effect.forEach(findings, (finding) => Console.error(formatFinding(finding)), {
    discard: true,
  });
  yield* Console.log(`Traits reviewed ${files.length} files: ${findings.length} findings.`);

  return assessmentExitCode(results);
}).pipe(
  Effect.catch((error) =>
    Console.error(`Traits review failed: ${globalThis.String(error)}`).pipe(Effect.as(2)),
  ),
);

process.exitCode = await Effect.runPromise(program);
