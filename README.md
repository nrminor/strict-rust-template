# Strict Rust Template

A strict Cargo workspace with a dependency-free example library and an optional, separately built reviewer.

Update the package names, repository URLs and lockfiles. New crates should inherit workspace lints. With rustup and [mise](https://mise.jdx.dev/) installed:

```sh
mise bootstrap --only tools
mise run check
```

## Optional Traits review

Preview with `mise run review:traits -- --dry-run`. Live review sends whole selected files to the decision provider and may incur charges. The isolated reviewer in `tools/traits-rs-experimental/` uses Clef by default.

For the macOS example, rename the project in the reviewer’s `.env.schema` and Keychain tasks in `mise.toml`. In a trusted checkout:

```sh
mise run review:credentials:account
mise run review:credentials:token
mise run traits:proxy  # leave running

# In another terminal, use the printed session ID:
mise set --file mise.local.toml TRAITS_PROXY_SESSION=SESSION_ID
mise run review:traits
```

Only attach trusted checkouts.

Require **check**, not **traits-review**. To run advisory PR review manually with Clef, set Actions variables `TRAITS_REVIEW_ENABLED=true` and `CLOUDFLARE_ACCOUNT_ID` and secret `CLOUDFLARE_API_TOKEN`. See [the workflow](.github/workflows/traits-review.yml).

## License

Template code and original documentation are [MIT-licensed](LICENSE). See [Third-party notices](THIRD_PARTY_NOTICES.md) for attribution and additional licenses.
