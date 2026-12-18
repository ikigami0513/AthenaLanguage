# Athena Roadmap (`ROADMAP.md`) — version 1.0

This document plans the implementation of Athena v1, from an empty repository to a release that passes the whole conformance suite. It defines the milestones, their order and dependencies, what each one delivers, and how it is declared done. It refers to `SPEC.md` v1.10, `STDLIB.md` v1.4, `BYTECODE.md` 1.0, `EBNF.md`, `DIAGNOSTICS.md` 1.0, `EMBEDDING.md` 1.0, and `CONFORMANCE.md` 1.0.

The roadmap gives **no dates**: it is a sequence of milestones, each with a relative size. Athena is developed alongside other work, and its schedule follows the needs of Project Aegis.

## Contents

1. Principles
2. Overview
3. Milestones
4. After v1
5. Process for Changes
6. `milestones.toml`

---

## 1. Principles

1. **Tests first.** At the start of a milestone, its conformance tests are written (or completed) before the code. A milestone is done when its tests pass, not when its code is written.
2. **Vertical slices.** From milestone 4 on, every milestone ends with programs that run with `athena run`, so the language is usable at every step.
3. **Two tracks at the start.** Thanks to `.athasm` (`BYTECODE.md` Section 16), the VM is built and tested without the compiler. Milestones 1 and 2 can progress in parallel, or alternate.
4. **Determinism from the first instruction.** Fuel, memory estimates, and the `wasm32` build are in place from milestone 2 on; they are never added afterwards.
5. **The specification is frozen per milestone.** A problem found during implementation is solved by a change of the documents (Section 5) before the code, never by a silent difference.
6. **No optimization before v1** beyond what the format requires. Performance work comes after the suite passes (Section 4).

---

## 2. Overview

| # | Milestone | Size | Depends on | Main conformance folders |
| :---: | :--- | :---: | :--- | :--- |
| 0 | Repository, runner, and corpus | M | — | (runner self-tests) |
| 1 | Lexer and parser | M | 0 | `lexical/`, `syntax/` |
| 2 | Bytecode, VM core, and `.athasm` | L | 0 | `bytecode/` |
| 3 | Resolver and type checker | L | 1 | `types/`, `control/`, `enums/`, `modules/`, `generics/` (compile-fail) |
| 4 | Code generation and `athena run` | M | 2, 3 | the folders of 3 (run-pass), `errors/` |
| 5 | Values, collections, and access modes | L | 4 | `values/`, `collections/`, `bindings/`, `readonly/` |
| 6 | Classes, traits, closures, and the GC | L | 5 | `classes/`, `closures/` |
| 7 | Coroutines, tasks, and generators | L | 6 | `async/` |
| 8 | Embedding API, conformance host, and determinism | M | 7 | `host/`, `determinism/` |
| 9 | Standard library, decorators, and reflection | L | 6 (8 for `std.time`) | `stdlib/`, `reflect/` |
| 10 | Testing, formatter, and packages | M | 9 | `testing/`, `fmt/`, `projects/` |
| 11 | Hot reload | M | 8, 9 | `host/` (reload tests) |
| 12 | Release 1.0 | M | all | `spec_examples/`, `tutorial/`, whole suite |

Sizes are relative: **S** a few evenings, **M** a few weeks of evenings, **L** about twice an M.

```text
0 ─┬─ 1 ── 3 ──┐
   └─ 2 ───────┴─ 4 ── 5 ── 6 ─┬─ 7 ── 8 ─┬─ 11 ─┐
                               └─ 9 ──────┴─ 10 ─┴─ 12
```

---

## 3. Milestones

### Milestone 0 — Repository, Runner, and Corpus (M)

**Goal:** everything needed to measure progress exists before the first line of the compiler.

- Cargo workspace with the crates of `EMBEDDING.md` Section 1, empty but building on native and `wasm32` in continuous integration.
- `athena-conformance`: parsing of `//@` directives and `//~` annotations, of `conformance.toml`, the result kinds of `CONFORMANCE.md` Section 11, reports, `--filter`, `--spec`, `--milestone`, `--coverage`. The runner tests itself on a small set of fake implementations.
- **Corpus, first pass:**
  - extraction of every code example of `SPEC.md` into `spec_examples/`, one file each, with directives;
  - extraction of the tutorial examples into `tutorial/`;
  - the rule identifiers of Section 12 of `CONFORMANCE.md`, listed in a file the coverage report reads.
- `stdlib/prelude.ath`, `stdlib/reflect.ath`, and the declaration files `stdlib/*.ath` extracted from `STDLIB.md`, used as compiler inputs later and as references now.

**Done when:** the runner runs the whole corpus against a stub `athena` that fails everything, and the coverage report lists every rule.

### Milestone 1 — Lexer and Parser (M)

- Hand-written lexer with the indentation algorithm (`EBNF.md` Section 2), f-strings, multiline strings, and every `E0xxx` diagnostic.
- Recursive-descent parser with a Pratt expression parser (`EBNF.md` Sections 3–8), the post-parse rules of Section 9 that belong to the parser, and every `E1xxx` diagnostic.
- Error recovery and the JSON diagnostic format (`DIAGNOSTICS.md` Sections 3 and 5).
- `athena check` stops after parsing at this milestone, with or without `--parse-only`; the option keeps this behavior once the later phases exist.

**Done when:** `lexical/` and `syntax/` pass, and every file of `spec_examples/` and `tutorial/` parses without error.

### Milestone 2 — Bytecode, VM Core, and `.athasm` (L)

- Data structures of `BYTECODE.md` Sections 2–4: bundle, `CompiledModule`, `Value`, slotmap heap, copy-on-write records.
- `postcard` encoding, content hash, and the complete **verifier** (Section 13).
- Interpreter loop with per-task frame stacks (never recursing on the Rust stack), every opcode of Section 7 except tasks and generators (7.14), fuel with both policies, memory estimates, traps with stack traces.
- A simple stop-the-world mark-and-sweep GC behind the interface of Section 4.4 (the incremental GC comes in milestone 6).
- `athena asm` and `athena disasm`, with the round-trip check.
- Native and `wasm32` builds of the VM run the same `.athasm` tests.

**Done when:** `bytecode/` passes on both targets, including hand-written `run-pass` and `run-trap` tests covering every opcode of 7.1–7.13.

### Milestone 3 — Resolver and Type Checker (L)

- Name resolution with two-pass module resolution, imports, visibility, shadowing, decorators, and the `E2xxx` diagnostics.
- Type checker: primitives, conversions, operators, inference of locals, contextual typing of literals, `Result` / `Option` flow (`try`, `catch`, `else`), `never`, definite assignment, enums and exhaustiveness, generics with bounds and descriptors, and the `E3xxx` diagnostics. Access modes (`E4xxx`) and async (`E5xxx`) are left to later milestones.
- The error type and the no-cascade rule.

**Done when:** the `compile-fail` tests of `types/`, `control/`, `errors/`, `enums/`, `modules/`, and `generics/` pass, and every `spec_examples/` file outside classes, closures, and async type-checks.

### Milestone 4 — Code Generation and `athena run` (M)

- Lowering of milestone 3's language subset to bytecode (`BYTECODE.md` Section 10): functions, control flow, `match`, `defer` / `errdefer`, `Result` propagation and conversions, enums, generics with descriptors.
- `athena run` and `athena build` for standalone programs, with entry points, exit codes, `print`, `std.env.args`, and `--hash-seed`.
- The first native `std` functions needed by tests (`std.math`).

**Done when:** the `run-pass` and `run-trap` tests of the folders of milestone 3 pass, and the first tutorial chapters run.

### Milestone 5 — Values, Collections, and Access Modes (L)

- Structs with memberwise constructors and `@no_memberwise`, copy semantics, arithmetic and compound-assignment traits, equality and hashing.
- `List`, `Dict`, `Set`, `Array`, `Slice`, `Range`, `str`, `Cell`, and their builtins with costs (`BYTECODE.md` Section 8.3); the normative sort.
- Access modes: `const`, `let`, readonly views, `const T` and `self T`, `let` parameters with copy-in / copy-out and exclusivity, `for let` and `IterableMut`, module state, and the `E4xxx` diagnostics.

**Done when:** `values/`, `collections/`, `bindings/`, and `readonly/` pass.

### Milestone 6 — Classes, Traits, Closures, and the GC (L)

- Classes with constructors, definite initialization, inheritance, `impl Parent:`, `@final`, `@abstract`, `@static`; traits with default methods, supertraits, witness tables, object safety, `is` / `as?`.
- Lambdas, nested functions, captures with their rules, `fn[weak self]`, `Weak[T]`.
- Replacement of the simple GC by the incremental tri-color GC with its write barrier; GC behavior must not change any test result.

**Done when:** `classes/` and `closures/` pass, and every earlier test still passes with the incremental GC, including the determinism of fuel and memory.

### Milestone 7 — Coroutines, Tasks, and Generators (L)

- Stackful coroutines, the FIFO scheduler, `spawn`, `await`, `Task[T]`, `join`, `on_done`, `Task.race`, `Task.all`, cancellation with unwinding, `sleep` and `with_timeout` on a manual clock.
- Generators with `yield`, user `Iterable` types.
- Async coloring, async `let` parameters, and the `E5xxx` diagnostics.

**Done when:** `async/` passes, using the test clock of `std.testing` for timing.

### Milestone 8 — Embedding API, Conformance Host, and Determinism (M)

- The complete API of `EMBEDDING.md`: `VmConfig`, host modules, extern classes and generational handles, async externs and tickets, events, roots, re-entrant calls, derives.
- `chost` and host scripts in the runner (`CONFORMANCE.md` Section 7).
- The `determinism/` folder, run on native and `wasm32` with exact fuel, memory peaks, traces, and suspension points.

**Done when:** `host/` (except reload) and `determinism/` pass on both targets.

### Milestone 9 — Standard Library, Decorators, and Reflection (L)

- Every module of `STDLIB.md`, in Athena where possible and native where required, with their declared costs.
- Custom decorators, documentation comments in metadata, `std.reflect` with its capabilities, then `std.json` (which depends on reflection).
- Standalone registration of `std.io`, `std.fs` with its root confinement, `std.env`, and the real clock.

**Done when:** `stdlib/` and `reflect/` pass.

### Milestone 10 — Testing, Formatter, and Packages (M)

- `athena test` with `@test`, mocks and their conformity checks, the stripping of test-only imports, and `std.testing`.
- `athena fmt` following `STYLE.md`.
- `athena.toml`, `athena.lock`, `athena add` for git dependencies, multi-module projects.

**Done when:** `testing/`, `fmt/`, and `projects/` pass (except reload projects).

### Milestone 11 — Hot Reload (M)

- `vm.reload` with version tracking, migration plans by field name and discriminant, `Migratable`, rehashing, module state migration, `@on_reload`.
- `athena check --previous` and the `E63xx` diagnostics.

**Done when:** the reload tests of `host/` and `projects/` pass.

### Milestone 12 — Release 1.0 (M)

- Every test of the suite passes on both targets; `--coverage` reports no rule without a test.
- The `herbier` example project runs completely.
- The tutorial is published from the conformance-checked examples (`TUTORIAL.md`).
- Binaries of `athena` for Linux, macOS, and Windows; crates published.
- Freeze: `SPEC.md` 1.10 (or later), `BYTECODE.md` 1.0, and conformance suite 1.0 are tagged together.

**Done when:** an implementation built from the tagged sources passes the tagged suite, and Athena is declared conforming to `SPEC 1.10`, `STDLIB 1.4`, `BYTECODE 1.0`.

---

## 4. After v1

Not planned in detail; listed in order of expected need for Project Aegis:

1. **Integration in Aegis:** the engine's host modules, its game loop driving `run_tasks` and `advance_time`, hot reload from the editor.
2. **Language server (LSP):** diagnostics from `athena check`, completion, go to definition, hover with docstrings.
3. **Debugger (DAP):** breakpoints, stepping, variable inspection, using the local names of debug builds.
4. **Performance:** superinstructions and caches that keep fuel and behavior identical (a new bundle format version if costs change).
5. **Language evolution:** the items of SPEC Section 18 (Out of Scope), each through the process of Section 5.

---

## 5. Process for Changes

When implementation reveals a gap or a contradiction in the documents:

1. The problem is written down with a test that shows it (a conformance test, possibly ignored at first).
2. The documents are updated: a new minor version of `SPEC.md` (with its "Changes since" section), and of `STDLIB.md`, `BYTECODE.md`, or `DIAGNOSTICS.md` when they are affected. A change of fuel costs or runtime semantics follows the bundle format rules (`BYTECODE.md` Section 15).
3. The tests are updated with `since` / `until` directives where needed.
4. Only then is the implementation changed.

A milestone is never closed with a known difference between the documents and the implementation.

---

## 6. `milestones.toml`

`conformance/milestones.toml` makes the milestones checkable (`CONFORMANCE.md` Section 11.3). Each milestone lists the folders and, when a folder is only partly in scope, the kinds or references it requires. Milestones are cumulative: milestone `n` also requires every test of milestones `0` to `n - 1`.

```toml
[[milestone]]
id = 1
name = "Lexer and parser"
folders = ["lexical", "syntax"]
also = [{ folder = "spec_examples", kind = "parse-only" }, { folder = "tutorial", kind = "parse-only" }]

[[milestone]]
id = 2
name = "Bytecode, VM core, and .athasm"
folders = ["bytecode"]
targets = ["native", "wasm32"]

[[milestone]]
id = 3
name = "Resolver and type checker"
folders = ["types", "control", "errors", "enums", "modules", "generics"]
kinds = ["compile-fail", "check-pass"]

[[milestone]]
id = 4
name = "Code generation and athena run"
folders = ["types", "control", "errors", "enums", "modules", "generics"]
```

| Key | Meaning |
| :--- | :--- |
| `id`, `name` | Milestone number and name, as in Section 3 |
| `folders` | Folders whose tests must all pass |
| `kinds` | Restricts `folders` to these test kinds |
| `specs` | Restricts `folders` to tests covering these references |
| `also` | Extra folders run in a given mode (`parse-only`) |
| `targets` | Targets on which the tests must pass (default: `native`) |
| `all` | `true` for the release: every non-ignored test of the suite, on both targets |

The `parse-only` mode runs `athena check --parse-only` on each file and expects no lexer or parser error, whatever the file's own kind (`CONFORMANCE.md` Section 11.3). It is a mode of the runner, not a test kind, and only milestone 1 uses it.

The complete file is `conformance/milestones.toml`.