---
name: use-named-combinators
subject: TypeScript code rebuilding an existing Effect combinator.
requirement: Use the named combinator when a match, flatMap or conditional
  reproduces it. For example, use `Option.toArray` for zero or one element,
  `Array.getSomes` to collect present values and `Effect.fromResult` to lift
  a Result. Pass a function directly when a lambda only forwards its argument.
applicability: Keep branches that perform distinct work. Keep a wrapper when
  passing the function directly changes inference, loses its receiver or
  passes extra arguments such as an index.
purpose: State the operation without making readers reconstruct it from branches.
---
