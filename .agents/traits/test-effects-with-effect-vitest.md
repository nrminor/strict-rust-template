---
name: test-effects-with-effect-vitest
subject: Vitest tests of computations that return an Effect.
requirement: Use `it.effect` from `@effect/vitest` and yield the computation
  inside the test. Use `it.live` when real services are part of the test,
  and `layer` for shared fixtures. Do not run the computation with
  `Effect.runPromise`, `Effect.runSync` or a separate runtime inside a plain
  Vitest test.
applicability: Plain tests suit pure functions. When testing a runtime boundary
  itself, exercise its public entry point.
purpose: Let the test runner own the scope, clock and fibers and report the
  full cause of a failure.
---
