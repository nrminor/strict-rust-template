---
name: rust-limit-nested-calls
subject: >-
  Rust calls, constructors and callbacks.
requirement: >-
  Allow at most one simple call inside another call or constructor. Bind
  deeper computations and any fluent chain used as an argument to a
  descriptive local first, even inside `Ok` or `Some`. Keep at most one
  level of inline callbacks; name the inner operation instead of nesting
  callbacks.
applicability: >-
  Count argument nesting, not successive methods on a receiver. A top-level
  chain is fine, as are `Ok(parse(input)?)` and `map(|x| normalize(x))`.
  Borrowing, `?` and `.await` do not add a call level.
purpose: >-
  Let readers follow execution order without unpacking a stack of calls.
---
Instead of `Ok(Path::new(path.trim_end_matches('\n')).canonicalize()?)`:

```rust
let root = path.trim_end_matches('\n');
let canonical_root = Path::new(root).canonicalize()?;

Ok(canonical_root)
```

Keep the pipeline intact, but outside the result constructor:

```rust
let eligible_paths = names
    .split_terminator('\0')
    .filter(|name| paths::eligible(name))
    .map(str::to_owned)
    .collect();

Ok(eligible_paths)
```
