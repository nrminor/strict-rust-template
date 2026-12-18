---
name: qualify-context-dependent-helpers
subject: Cross-module calls to exported TypeScript helpers whose names do not
  independently identify their domain or purpose.
requirement: Call context-dependent helpers through a meaningful owning module
  qualifier, such as Assessment.assess or Assessment.preparePanel. Use a namespace
  import or an existing exported module namespace rather than importing or
  destructuring these helpers into bare local bindings.
applicability: Module-internal helpers may remain unqualified. Self-describing
  exported names do not require qualification solely for uniformity. Use the
  existing module boundary; do not create wrapper objects, namespace declarations,
  or re-export modules solely to add a qualifier.
purpose: Make the source and purpose of an operation visible at its call site
  without repeating the module name in every helper name.
---

Prefer a module-qualified application call:

```ts
import * as Assessment from "./assessment.ts";

const panel = yield* Assessment.preparePanel(configuration);
const result = yield* Assessment.assess(profile, panel, modelSettings);
```

Avoid bare cross-module calls such as `assess(profile, panel, modelSettings)`.
A private helper called within its defining module may still use a short name
such as `preparePanel` or `addAmount`.
