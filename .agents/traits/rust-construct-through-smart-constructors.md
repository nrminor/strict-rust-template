---
name: rust-construct-through-smart-constructors
subject: >-
  Project-owned Rust structs with more than one field, including tuple structs.
requirement: >-
  Provide a smart constructor and route every construction through it. Keep
  fields inaccessible to external literal construction. Use a fallible
  constructor returning a Result when checking inputs can reject them, and an
  infallible constructor when no check can fail. Builders and test fixtures
  must also honor this path.
applicability: >-
  Only the constructor implementation may assemble the raw struct. Do not
  bypass checks with struct update syntax, a tuple constructor, a derived
  default or a deserialization path. Pattern matching an existing value is not
  construction.
purpose: >-
  Establish the invariants once and preserve them for all callers.
---
