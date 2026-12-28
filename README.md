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
mise run check
```

`check` verifies the workspace, the isolated reviewer and the Bash tasks without model credentials. The first build may download locked dependencies. `check:rust` runs the workspace checks with all features and again without defaults. `check:traits-rust` builds and tests the reviewer itself. Neither runs a model.

Use `mise run fmt` to format the project. For continuous feedback, run `mise run bacon:check`, `mise run bacon:build` or `mise run bacon:nextest`. The Bacon `full-check` job runs only `check`. `mise run mbx:tui` shows Mr. Boxington’s build activity.

## Traits review

Preview changed files and request counts without credentials after the first build:

```sh
mise run review:traits -- --dry-run
```

The Rust reviewer applies the project's `.agents/traits/rust-*.md` rules to Rust files under `crates/` and to its own source and tests. It fails before sending a request if a selected file has no applicable rules. Manage MCP and rule derivation separately if needed.

**`mise run review:traits` sends source to the configured decision provider (Cloudflare Clef by default) and can incur charges.** `mise run check` never invokes it.

The diff selects files, not lines. Local review compares the working tree with the common ancestor of `main` and `HEAD` and includes eligible untracked files. PR review compares the pinned head with its merge base. Both review whole files in excerpts of up to 200 lines. A new commit does not reset the comparison.

For local review on macOS, replace `strict-rust-template` in `tools/traits-rs-experimental/.env.schema` and the Keychain tasks in `mise.toml` with your project's name. In a trusted checkout, store the credentials once and start a Clef-only proxy:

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

### Change providers

The CLI uses Clef as an example, not a requirement. Implement `rhema_decision::DecisionProvider` alongside `tools/traits-rs-experimental/src/clef.rs` and select it in `src/main.rs` inside that tool. Reuse `proxy.rs` for session validation and transport. For different request sizes use `Plan::with_limits` in both preview and live paths. Validate the final wire size in the adapter. The Rust reviewer does not need a generation model.

For a new decision provider, update `tools/traits-rs-experimental/.env.schema` and the adjacent `ci/.env.schema`, the Keychain tasks in `mise.toml` and the review step's credential names in `.github/workflows/traits-review.yml`. Restrict substitution to the exact provider route and authorization header.

### Pull requests

Require **check**, not **traits-review**. Verification needs no model credentials. A live review can send whole changed files to the provider. Both preview and review reject plans over 50 files, 512 KiB of source or 2,000 trait assessments before inference. Split oversized changes rather than treating partial coverage as success.

1. To opt in with Clef, set Actions variables `TRAITS_REVIEW_ENABLED=true` and `CLOUDFLARE_ACCOUNT_ID`, plus a dedicated `CLOUDFLARE_API_TOKEN` Actions secret. Templates do not copy these settings. Without opt-in the job skips; missing credentials after opt-in are an error.
2. From **Actions → Traits review → Run workflow**, select `main` and enter an open PR number targeting `main`. Check the source before authorizing a fork review. The workflow prepares the reviewer and rules from the trusted base, reads pinned Git blobs without executing PR code and runs `mise run review:traits:ci` with a fresh proxy.
3. For automatic review, first [check the Actions event policy](https://gh.io/securely-using-pull_request_target) (public repositories block this trigger by default), then uncomment `pull_request_target` and its filters in the workflow. Keep the trusted checkout and same-repository guard. Draft and fork PRs remain manual; newer automatic runs cancel superseded ones.

The PR head receives a `traits-review` status. Exit 0 means no findings or no eligible files. Exit 1 means violations or inconclusive assessments: inspect the cited lines against the rule. Exit 2 or a setup failure means review was incomplete; fix the error and rerun. Findings are advisory, not proof of a defect.

## License

Template code and original documentation are [MIT-licensed](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for attribution and additional licenses.
