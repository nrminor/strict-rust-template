---
name: sequence-effects-with-gen
subject: TypeScript sequences where later operations use earlier results.
requirement: Write dependent Effect sequences with `Effect.gen` or `Effect.fn`.
  Bind each needed result with `yield*` before using it in an argument, literal
  or conditional. Apply retries, timeouts, providers and error handlers that
  govern the whole sequence outside the generator. Use `Option.gen` or
  `Result.gen` when nested callbacks need an earlier binding.
applicability: Mapping one result or failure, or a single flatMap into one
  final call, does not require a generator.
purpose: Readers can see execution order, data dependencies and which operations
  a policy covers.
---
