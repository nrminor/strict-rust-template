# Strict Rust Template

`crates/greeting` is a dependency-free Rust library. Node, pnpm and Effect are development tools for review, not part of the Rust build or runtime.

## Start a project

With Rust installed through rustup, build and test the Rust workspace without Node, pnpm or mise:

```sh
cargo build --locked --workspace
cargo test --locked --workspace
```

In a new repository, update the package names and repository URLs in the manifests, then refresh the lockfiles for any renamed packages. Keep crates and packages unpublished unless you intend to distribute them. New crates under `crates/` should inherit `[lints]` with `workspace = true` as `crates/greeting` does.

The integration tests in `crates/greeting/tests/greet.rs` pair examples with a property: removing the greeting from the output recovers the original nonempty name. `proptest` is a dev dependency. Keep failing seeds that reproduce a bug under version control.

## Development checks

With [mise](https://mise.jdx.dev/) installed, run:

```sh
mise bootstrap --only tools,task
mise run check:offline
```

`mise run check:rust` checks formatting, then runs Clippy, `deslop-please`, Nextest, doctests and documentation checks with all features and again without defaults. It finishes with a locked build. The pinned `deslop-please` release provides binaries for Apple Silicon and Linux x86-64 and ARM64. `mise run mbx:tui` shows Mr. Boxington’s build activity.

`mise run build` and `mise run test` run Cargo directly. `mise run check:typescript` verifies only the review tooling.

The full offline check also runs ShellCheck, shfmt and the TypeScript checks. It requires no model credentials. Use `mise run fmt` to format the project. `mise bootstrap --only repos` optionally checks out the read-only Effect references.

Run `mise run bc` for Bacon’s compile watcher, `mise run bb` for builds or `mise run bn` for Nextest. Lines start unwrapped; `w` toggles wrapping, `c` selects Clippy, and `t` selects Nextest. The `full-check` job runs only `check:offline`, never model review.

## Traits review

The optional Rust reviewer runs without Node or pnpm. Run `mise run check:traits-rust` to build and test it, then `mise run review:traits:rust -- --dry-run` to preview changed files and request counts without credentials. It also reviews its own Rust source and tests. For a live review, set up only the two Clef entries below, start `mise run traits:proxy:rust` in a trusted checkout, and run `TRAITS_PROXY_SESSION=SESSION_ID mise run review:traits:rust` in a second terminal. The session grants access to Clef only. The default reviewer, MCP and PR checks still use the TypeScript implementation.

`mise run check` runs offline verification first, then `mise run review:traits` sends selected changed source and tests to Cloudflare Clef. Use `mise run check:offline` instead to avoid sending code or incurring model charges.

The reviewer selects `rust-*` traits for Rust under `crates/` and TypeScript traits for TypeScript source, tests and the reviewer itself. For the stock MCP `check_traits` tool, pass one language per request with explicit `traitNames`; omitting names applies the entire catalog to every selected file.

Before configuring local credentials, replace the project name in `.env.schema`, `tools/traits/.env.schema` and the Keychain tasks in `mise.toml` so your project uses separate accounts.

Local review and Traits MCP share a single explicit Varlock proxy session. On macOS, set up the project’s Keychain entries once in a trusted checkout:

```sh
mise run review:credentials:account
mise run review:credentials:token
mise run traits:credentials:key
```

Run `mise run traits:proxy` in that checkout (the default jj workspace if using jj), approve access, and leave it running. In each consuming checkout, including the first, replace `SESSION_ID` with the printed ID:

```sh
mise set --file mise.local.toml TRAITS_PROXY_SESSION=SESSION_ID
mise run review:traits
```

Use `mise run traits:connect` to connect OpenCode, or `mise run --raw --quiet traits:mcp` for another MCP client. Stop the proxy with Ctrl-C. Missing or stopped sessions fail rather than starting a new one. Update the untracked `mise.local.toml` and reconnect MCP after a restart.

The proxy permits authorization-header substitution only on the configured account’s Clef POST and OpenAI’s Responses POST. Both clients can use both billable routes. Only attach trusted checkouts; a session ID does not isolate processes running as the same user.

GitHub CI runs the offline checks without credentials. The separate **Traits review** workflow uses trusted base code to review pinned PR source. To enable model review in a generated repository, set the Actions variable `CLOUDFLARE_ACCOUNT_ID` and Actions secret `CLOUDFLARE_API_TOKEN`. These settings are not copied when using a template. Until they are configured, disable the Traits review workflow in GitHub Actions or expect its credential check to fail; offline CI still runs.

The Traits review gate requires zero unresolved findings. Fix violations and investigate inconclusive results. A maintainer may resolve a specific false positive in the PR review by recording the source revision, file and location, trait, evidence, and explicit approval. General approval of this policy does not resolve any finding. Changes relevant to the finding or trait invalidate that resolution and require review again.

The CLI and `traits-review` status still fail when any finding is reported, even if a maintainer resolves it; approval does not make the check green. If branch protection requires that status, a maintainer with an authorized GitHub bypass must use it for that PR after confirming every finding is resolved and the other required checks pass. If no bypass is available, the PR remains blocked. Operational errors are not findings and must be fixed and the review rerun; they cannot be resolved as false positives.

## License

Template code and original documentation are [MIT-licensed](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for the vendored traits and lint material; this repository does not relicense files without an upstream license.
