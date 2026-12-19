# Athena conformance suite — first pass (milestone 0)

Test files written against `SPEC.md` v1.10, `STDLIB.md` v1.4, `BYTECODE.md` 1.0, `DIAGNOSTICS.md` 1.0, and `CONFORMANCE.md` 1.0. Formats, directives, and annotations are those of `CONFORMANCE.md`.

## Contents

| Folder | Contents |
| :--- | :--- |
| `spec_examples/` | The 59 Athena examples of `SPEC.md`, one file each (`sNN_MM_<heading>.ath`, NN = SPEC section) |
| `tutorial/` | The 19 code examples of the tutorial v1.5, one folder per chapter |
| `lexical/`, `syntax/`, `bindings/`, `types/`, `control/`, `errors/`, `collections/`, `values/`, `enums/`, `modules/`, `generics/`, `closures/`, `classes/`, `readonly/`, `async/`, `host/`, `testing/` | 154 single-file `compile-fail` and `warn` tests: at least one per error code `E0xxx`–`E6xxx` and per warning `Wxxxx` |
| `projects/` | 16 multi-module negative tests (private imports, packages, entry points, manifests, mocks, hot reload checks), the `herbier` example project, and `herbier_tests`, which runs its tests |
| `bytecode/` | 21 `bytecode-reject` tests (`E7xxx`) and 2 VM tests in `.athasm` that run without the compiler |
| `host_modules/` | `chost.ath`, the declarations of the conformance host (`CONFORMANCE.md` Section 7) |
| `milestones.toml` | The folders each milestone of `ROADMAP.md` must pass |

Folders named in `CONFORMANCE.md` but still empty (`reflect/`, `stdlib/`, `fmt/`, `determinism/`) are created with their first tests.

Every code of `DIAGNOSTICS.md` (185 codes) has a test.

Three positive tests pin values that every implementation must reproduce exactly: `values/hash_seed_0.ath` and `values/hash_seed_7.ath` (SipHash-1-3 hashes, computed with a reference implementation checked against the published SipHash test vectors) and `types/float_text_form.ath` (the text form of floats).

## Status of the examples

- **Fragments.** Most examples of the SPEC and the tutorial use names they do not declare (`Npc`, `PlayerHandle`, `Inventory`, ...). They are marked `//@ fragment: true`: milestone 1 runs them in parse-only mode, and milestone 0 completes them one by one (declarations added, `fragment` removed) so that milestone 3 can type-check them.
- **Wrapping.** In 13 SPEC examples and 4 tutorial chapters, top-level statements were moved into a function `example()` (marked by a comment), because a module may only hold declarations.
- **Complete tutorial chapters:** 1, 2, 4, 6, 10, and 13 declare everything they use and are real `check-pass` tests.

## The herbier project

`projects/herbier` is a complete program in four modules (`herbier.model`, `herbier.catalog`, `herbier.report`, `app.main`): it reads `data/herbs.txt`, rejects three malformed lines with warnings, builds a catalog, and prints a report (`expected.stdout`, computed independently). It exercises enums with payloads and discriminants, structs with memberwise constructors, a class with `let self` methods and `self T` accessors, `Iterable` with a generator, `try`, `catch:`, `else:`, error traits, `std.fs`, `std.env`, and `std.text`. `projects/herbier_tests` runs its four `@test` functions with `athena test`.

## Ignored tests and why

| Test | Reason |
| :--- | :--- |
| `projects/neg_e6104_construct_needs_newer_format` | No bundle format newer than 1.0 exists yet |

## Caveat

No implementation exists yet: these tests were written by hand against the documents, not run. Expect a few to be wrong in details (an extra warning, a column, a construct that turns out invalid). When the compiler disagrees with a test, decide which one is wrong with the process of `ROADMAP.md` Section 5: either the test is fixed, or the documents are.