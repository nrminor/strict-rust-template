# Third-party notices

## Crosshatch Traits

The experimental Rust reviewer adapts the assessment instructions and criteria from [Traits 0.5.16, `TraitEvaluation.ts`](https://github.com/crosshatch/traits/blob/a29081269c28364f31df445805b9ce552fcc1a60/traits/TraitEvaluation.ts) to Rust. Copyright (c) 2026 Crosshatch Labs Inc. The adapted material is covered by the [Apache License 2.0](tools/traits-rs-experimental/LICENSE-APACHE).

## Effect Traits

The [Effect Traits README](https://github.com/devinjameson/effect-traits/tree/21dd059ded3891923eb730cb8badb699647a804e) invites consuming projects to copy and commit selected files. Neither revision below includes a license file. The upstream material belongs to its authors and is not covered by this repository's MIT license.

The following files retain the text from [revision `1efd21ef3d395b47f32d71ca2d8475095edad237`](https://github.com/devinjameson/effect-traits/tree/1efd21ef3d395b47f32d71ca2d8475095edad237), except for a YAML block-scalar repair in `read-time-and-randomness-through-effect.md`.

- `.agents/traits/avoid-nested-ternaries.md`
- `.agents/traits/compose-views-by-visible-role.md`
- `.agents/traits/constrain-match-results-once.md`
- `.agents/traits/derive-tagged-constructors.md`
- `.agents/traits/explain-surprises-not-statements.md`
- `.agents/traits/keep-effect-import-names.md`
- `.agents/traits/keep-predicates-pure.md`
- `.agents/traits/name-derived-model-values-next.md`
- `.agents/traits/name-domain-decisions.md`
- `.agents/traits/name-option-bindings-maybe.md`
- `.agents/traits/name-parameters-with-an-object.md`
- `.agents/traits/name-ui-messages-as-facts.md`
- `.agents/traits/prefer-effect-array-helpers.md`
- `.agents/traits/prefer-union-variant-guards.md`
- `.agents/traits/qualify-variant-constructors.md`
- `.agents/traits/read-time-and-randomness-through-effect.md`
- `.agents/traits/represent-missing-lookups-explicitly.md`
- `.agents/traits/reserve-early-returns-for-guards.md`
- `.agents/traits/separate-top-level-definitions.md`
- `.agents/traits/space-control-flow-by-phase.md`
- `.agents/traits/tag-each-failure-reason.md`

The following files are unchanged from [revision `21dd059ded3891923eb730cb8badb699647a804e`](https://github.com/devinjameson/effect-traits/tree/21dd059ded3891923eb730cb8badb699647a804e):

- `.agents/traits/declare-each-list-once.md`
- `.agents/traits/dispatch-unions-exhaustively.md`
- `.agents/traits/give-each-job-its-own-module.md`
- `.agents/traits/give-each-step-one-job.md`
- `.agents/traits/model-exclusive-phases-as-variants.md`
- `.agents/traits/name-composed-definitions.md`
- `.agents/traits/name-options-by-purpose.md`
- `.agents/traits/prefer-direct-types.md`
- `.agents/traits/write-literal-values-in-pascal-case.md`

The template also adapts the following rules from that revision:

- `.agents/traits/pipe-the-value-being-transformed.md` combines the earlier rule with `choose-pipes-by-step-count`.
- `.agents/traits/prefer-effect-owned-test-fixtures.md` incorporates `fake-effect-boundary-services`.
- `.agents/traits/sequence-effects-with-gen.md`, `.agents/traits/test-effects-with-effect-vitest.md`, and `.agents/traits/use-named-combinators.md` use the template's terminology, pinned APIs and collection conventions.

## Anti-slop

The following MIT notice covers the traits adapted from K-Mistele/anti-slop. Vendored Oxlint rules retain their [upstream provenance](tools/oxlint/anti-slop/UPSTREAM.md) and license notices.

### Anti-slop traits MIT license notice

```text
MIT License

Copyright (c) 2026 Dillon Mulroy

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
