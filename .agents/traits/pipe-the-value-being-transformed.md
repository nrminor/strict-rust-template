---
name: pipe-the-value-being-transformed
subject: TypeScript transformations with Effect-style functions.
requirement: Prefer a direct data-first call for one transformation. For two or
  more, start with the value and pipe it through data-last steps in execution
  order. Name an intermediate result when the name explains its role.
applicability: Constructors do not count as transformations. A single step on a
  multiline expression can use `.pipe(step)` to keep the step and its arguments
  together.
purpose: Readers can follow the value without unpacking nested calls or a
  one-step pipeline.
---
