---
name: rust-use-module-directories
subject: >-
  Rust modules defined in their own source files.
requirement: >-
  Place each out-of-line module in a directory bearing its name with `mod.rs`
  as the entry point. Use `parse/mod.rs` rather than `parse.rs`, including for
  leaf modules. Never put `parse.rs` alongside a `parse/` directory.
applicability: >-
  Crate roots such as `lib.rs`, `main.rs`, build scripts, integration test
  targets, examples and benchmarks are not child modules. Inline modules have
  no separate source file.
purpose: >-
  Keep one predictable location for a module as it gains children.
---
