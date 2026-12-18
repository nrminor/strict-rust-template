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

**`mise run review:traits` sends source to Cloudflare Clef and can incur charges.** `mise run check` never invokes it.

The diff selects files, not lines. Local review compares the working tree with the common ancestor of `main` and `HEAD` and includes eligible untracked files. PR review compares the pinned head with its merge base. Both review whole files in excerpts of up to 200 lines. A new commit does not reset the comparison.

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

**Require the `check` CI job, not `traits-review`.** The reviewer exits `0` for no findings (including no eligible files), `1` for violations or inconclusive assessments, and `2` when it cannot complete the review. Both nonzero outcomes turn the separate PR status red. Inspect the log to distinguish findings from a failed review. GitHub does not copy branch rules to repositories created from a template.

Check the reported file and line range against the rule before changing code. A finding is advice, not proof of a defect.

## License

Template code and original documentation are [MIT-licensed](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for attribution and additional licenses.
