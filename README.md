# Strict Rust Template

A Cargo workspace with a dependency-free greeting library, strict checks and a separate Rust reviewer. The reviewer has its own manifest and lockfile; it never enters the application's dependency graph.

## Start a project

With rustup installed:

```sh
cargo build --locked --workspace
cargo test --locked --workspace
```

Update package names and repository URLs in the manifests, then refresh the affected lockfiles. Keep crates unpublished unless you intend to distribute them. New crates under `crates/` should inherit the workspace lints with `workspace = true` under `[lints]`.

The greeting tests pair examples with a property: removing the greeting from the output recovers the original nonempty name. `proptest` is a dev dependency. Keep failing seeds that reproduce a bug under version control.

## Development checks

With [mise](https://mise.jdx.dev/) installed:

```sh
mise bootstrap --only tools
mise run check:offline
```

`check:offline` verifies the workspace, the isolated reviewer and the Bash tasks without model credentials. The first build may download locked dependencies. `check:rust` runs the workspace checks with all features and again without defaults. `check:traits-rust` builds and tests the reviewer itself. Neither runs a model.

Use `mise run fmt` to format the project. For continuous feedback, run `mise run bacon:check`, `mise run bacon:build` or `mise run bacon:nextest`. The Bacon `full-check` job runs only `check:offline`. `mise run mbx:tui` shows Mr. Boxington’s build activity.

## Traits review

Preview changed files and request counts without credentials after the first build:

```sh
mise run review:traits -- --dry-run
```

The Rust reviewer applies the project's `.agents/traits/rust-*.md` rules to Rust files under `crates/` and to its own source and tests. It fails before sending a request if a selected file has no applicable rules. Manage MCP and rule derivation separately if needed.

**Live review sends selected source to Cloudflare Clef and can incur charges.** `mise run review:traits` runs only the review. `mise run check` runs `check:offline` first and then the same live review.

For local review on macOS, replace `strict-rust-template` in `tools/traits/.env.schema` and the Keychain tasks in `mise.toml` with your project's name. In a trusted checkout, store the credentials once and start a Clef-only proxy:

```sh
mise run review:credentials:account
mise run review:credentials:token
mise run traits:proxy
```

Leave the proxy running. In a second terminal, replace `SESSION_ID` with the printed session ID:

```sh
mise set --file mise.local.toml TRAITS_PROXY_SESSION=SESSION_ID
mise run review:traits
```

Only attach trusted checkouts. Stop the proxy with Ctrl-C and update the untracked `mise.local.toml` after a restart. Missing or stopped sessions fail rather than starting a new one. The proxy substitutes the token only in the authorization header for the configured account's Clef POST.

GitHub CI runs the offline checks without credentials. The separate **Traits review** workflow builds the reviewer from the trusted base before supplying credentials to a one-shot Varlock proxy. It reads proposed source as pinned Git blobs without checking out or executing the PR. Set the Actions variable `CLOUDFLARE_ACCOUNT_ID` and secret `CLOUDFLARE_API_TOKEN` in the generated repository. Templates do not copy these settings. Until configured, live review fails closed; offline CI still runs.

The Traits review gate requires zero unresolved findings. Fix violations and investigate inconclusive results. A maintainer may resolve a specific false positive in the PR review by recording the source revision, file and location, trait, evidence, and explicit approval. General approval of this policy does not resolve any finding. Changes relevant to the finding or trait invalidate that resolution and require review again.

The CLI and `traits-review` status still fail when any finding is reported, even if a maintainer resolves it; approval does not make the check green. If branch protection requires that status, a maintainer with an authorized GitHub bypass must use it for that PR after confirming every finding is resolved and the other required checks pass. If no bypass is available, the PR remains blocked. Operational errors are not findings and must be fixed and the review rerun; they cannot be resolved as false positives.

## License

Template code and original documentation are [MIT-licensed](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for attribution and additional licenses.
