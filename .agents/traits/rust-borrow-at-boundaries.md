---
name: rust-borrow-at-boundaries
subject: >-
  Rust parameters whose values are only inspected.
requirement: >-
  Borrow an input when the operation only reads it. Prefer a view such as
  `&str` or `&[T]` when the owner type adds no relevant capability.
applicability: >-
  Taking ownership is appropriate when consuming, storing or transferring a
  value, enforcing a state transition or satisfying a required interface.
  Passing a small Copy value by value is fine.
purpose: >-
  Let callers retain their data without cloning it for the callee.
---
