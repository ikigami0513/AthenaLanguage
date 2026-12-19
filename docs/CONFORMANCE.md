# Athena Conformance Suite (`CONFORMANCE.md`) — version 1.0

This document defines the conformance suite of Athena, stored in the `conformance/` directory of the repository: what a test is, how it is written, how it is run, and what "conforming" means. The suite is the executable form of `SPEC.md` v1.10, `STDLIB.md` v1.4, `BYTECODE.md` 1.0 (including its `.athasm` assembly format, Section 16), and `EBNF.md`. The Rust implementation is developed against it: a milestone is reached when the tests of its scope pass.

## Contents

1. Principles
2. Directory Layout
3. Test Kinds
4. Single-File Test Format
5. Inline Diagnostic Annotations
6. Multi-Module Tests
7. The Conformance Host
8. Formatter Tests
9. Determinism Tests
10. Bytecode Tests
11. The Test Runner
12. Coverage of the Specification
13. Versioning and Conformance Claims
14. Examples
15. Decisions

---

## 1. Principles

1. **Every normative rule is tested.** Each rule of the specification documents has at least one test that shows it working and, if the rule rejects something, at least one test that shows the rejection (Section 12).
2. **A test is an ordinary Athena program.** Expectations are written in comments that the compiler ignores, so a test file is valid input for `athena run`, `athena check`, and editors.
3. **Exact expectations.** A passing test produces exactly the expected output, exit code, diagnostics, or trap; nothing more, nothing less (Section 11.2).
4. **Implementation independence.** Tests rely only on observable behavior defined by the specification: standard output, exit codes, diagnostic **codes** and positions, trap kinds and positions, fuel, and estimated memory. They never depend on message wording, timing, or internal data structures.
5. **Determinism.** Every test gives the same result on every platform and on both native and `wasm32` targets.

---

## 2. Directory Layout

```text
conformance/
  lexical/            EBNF Section 1–2: literals, strings, comments, indentation
  syntax/             EBNF Sections 3–8: declarations, statements, expressions, patterns
  types/              SPEC 0, 3: primitives, conversions, operators, never
  bindings/           SPEC 4: comptime, const, let, scoping, shadowing, module state, Cell
  control/            SPEC 5: if, if let, loops, labels, ranges
  errors/             SPEC 2–3: Result, Option, try, catch, defer, errdefer, assert
  collections/        SPEC 7: List, Dict, Set, Array, Slice, str
  values/             SPEC 8: structs, copy semantics, memberwise constructors, operators, inout
  enums/              SPEC 9: discriminants, patterns, exhaustiveness
  modules/            SPEC 10, 1: imports, visibility, packages, entry points, exit codes
  generics/           SPEC 11
  closures/           SPEC 12
  classes/            SPEC 6: classes, traits, constructors, is / as?
  readonly/           SPEC 4, 8: access modes, const T, self T, for let, exclusivity
  async/              SPEC 13: coroutines, tasks, cancellation, generators
  reflect/            SPEC 14
  host/               SPEC 15: extern, boundary, hooks, determinism, hot reload
  testing/            SPEC 16: @test, mocks, test clock
  stdlib/             STDLIB.md, one folder per module (math/, random/, json/, ...)
  spec_examples/      every code example of SPEC.md, one file each (rule A46)
  tutorial/           every example of the tutorial v1.5, one folder per chapter
  projects/           multi-module tests (Section 6), including the herbier project
  fmt/                formatter tests (Section 8)
  determinism/        cross-target tests with exact fuel and memory (Section 9)
  bytecode/           bundle and verifier tests (Section 10)
  host_modules/       declaration and mock files of the conformance host (Section 7)
```

- **Naming:** a test file is a module, so its name must be a valid module name: `snake_case`, starting with a letter. Names describe the behavior tested: `shadow_sibling_blocks.ath`, `add_assign_required.ath`.
- **Folder:** the folder of a test is its top-level folder under `conformance/`. Rules about `determinism/` (Section 9) also apply to its subfolders.
- **One rule per test.** A test checks one behavior. Several closely related cases of the same rule may share a file.
- **Positive and negative tests side by side:** `for_let_list.ath` (run-pass) next to `for_let_set_rejected.ath` (compile-fail).

---

## 3. Test Kinds

| Kind | The test passes when | Typical folder |
| :--- | :--- | :--- |
| `run-pass` | It compiles without error, runs, and produces the expected stdout, stderr, and exit code (default 0) | most |
| `compile-fail` | Compilation produces exactly the annotated errors (Section 5), and nothing runs | most |
| `check-pass` | `athena check` succeeds; the program is not run (used for declaration-only files) | `host_modules/`, `stdlib/` |
| `run-trap` | It compiles, runs, and stops with the expected `VmTrap` kind at the expected line; stdout up to the trap matches | `types/`, `collections/`, ... |
| `warn` | It compiles with exactly the annotated warnings, then behaves as `run-pass` | `values/`, `errors/` |
| `test-pass` | `athena test` reports that every `@test` function passes | `testing/` |
| `test-fail` | `athena test` reports the expected failing `@test` functions, and every other one passes. Always a multi-module test, because only `conformance.toml` can name the failing functions (Section 6) | `testing/` |
| `fmt` | `athena fmt` turns the input into the expected output, and is idempotent (Section 8) | `fmt/` |
| `bytecode-reject` | Loading the bundle fails with the expected load error (Section 10) | `bytecode/` |

`run-pass` and `run-trap` also apply to `.athasm` files (Section 10): the bundle is assembled, then run without the compiler. Section 4.2 gives the directives each kind allows.

---

## 4. Single-File Test Format

### 4.1 Directives

A test starts with a **header** of directive lines of the form `//@ key: value`. To the compiler they are ordinary line comments.

- **Position:** the header starts at the first line of the file and ends at the first line that is not a directive. No blank line or other comment may interrupt it. Any later line whose first characters, after optional spaces or tabs, are `//@` is an error of the runner, even inside a string or a block comment. The same holds for an indented directive in the header.
- **Form:** `//@`, one space, the key, a colon, one space, and the value. The colon and its space may end the line only when the value is empty.
- **Values:** the value of `stdout` and `stderr` is the rest of the line, kept exactly as written, trailing spaces included. An empty value expects an empty line. Spaces around any other value are ignored, and an empty value is an error.
- **Integers:** they are written in decimal, without a sign, a leading zero, or a digit separator. `exit` is in `0..=255`; every other integer is an unsigned 64-bit number.
- **Repetition:** only `stdout` and `stderr` may be repeated.
- **Encoding:** as in any source file, a byte order mark at the start is ignored, and lines end with `LF` or `CR LF` (`EBNF.md` Section 1.1).

| Directive | Values | Default | Meaning |
| :--- | :--- | :--- | :--- |
| `kind` | a kind of Section 3 | — (required) | Test kind |
| `spec` | one or more references, separated by commas: `SPEC 4.no-shadowing`, `STDLIB std.json`, `BYTECODE 7.8`, `EBNF 2.3`, `A47`, `B14`, `C6` | — (required) | What the test covers (Section 12) |
| `since` | language version | `1.7` | First version where the expectation holds |
| `until` | language version | no limit | Last version where the expectation holds, included |
| `stdout` | one line of text | empty | One expected line of standard output; repeat the directive for several lines |
| `stdout-file` | file name | — | Expected stdout in a sibling file, for long outputs |
| `stderr` | one line of text | empty | Same, for standard error |
| `exit` | integer | `0` (`1` for an `Err`, `2` for a trap) | Expected exit code of `athena run` |
| `trap` | `Kind @ line` | — | Expected trap and the line of the trapping instruction, in the test file or, for a multi-module test, in the file of the entry module |
| `args` | space-separated words | none | Arguments passed after `--` |
| `hash-seed` | integer | `0` | `--hash-seed` |
| `fuel-limit` | integer | unlimited | Fuel budget of the run |
| `fuel-policy` | `trap` \| `yield` | `trap` | Fuel policy |
| `fuel` | integer | not checked | Exact fuel consumed by the whole run; `determinism/` only (Section 9) |
| `memory-peak` | integer (estimated bytes) | not checked | Exact memory peak of the whole run; `determinism/` only (Section 9) |
| `fuel-trace` | file name | not checked | Expected fuel at the entry of the traced calls, in a sibling file; `determinism/` only (Section 9) |
| `suspend-points` | comma-separated line numbers | not checked | Lines where running out of fuel suspended a task; `determinism/` only (Section 9) |
| `memory-limit` | integer (estimated bytes) | unlimited | Heap limit |
| `release` | `true` \| `false` | `false` | Build with `--release` (asserts removed) |
| `modules` | comma-separated module paths | all standalone modules | Modules registered by the host for this test |
| `capabilities` | comma-separated, `-` to remove | standalone set | For example `-std.reflect.private` |
| `host` | `none` \| `conformance` | `none` | Use the conformance host (Section 7) |
| `host-script` | file name | — | Scripted host responses (Section 7.3) |
| `reject` | load error code (`E7xxx`) | — | Expected load error of a `bytecode-reject` test |
| `check-warnings` | `all` | warnings not compared | The reported warnings must be exactly the annotated ones (Section 5.2); `warn` tests always compare them |
| `roundtrip` | `true` \| `false` | `false` | For `.athasm` tests: also check that `disasm` then `asm` gives back the same bytes |
| `fragment` | `true` \| `false` | `false` | The example uses names it does not declare (extracted from the documents). Only `parse-only` mode applies until the test is completed; every other mode reports it as `ignored` |
| `targets` | `native` \| `wasm32` | both | Restrict the test to one target. The reason is given in an ordinary comment right after the header; the runner does not check it |
| `ignore` | reason | — | The test is skipped and reported as ignored |

Unknown directives are an error of the runner, so that typos never silently disable a check. So is a directive used in a kind, a file, or a folder that does not allow it (Section 4.2).

**Versions:** `since` and `until` are compared number by number (`1.10` is later than `1.9`) with the version of `SPEC.md` that the suite covers (Section 13). A test outside its range is reported as `ignored`. A `since` later than `until` is an error of the runner.

In `conformance.toml` (Section 6), a directive that takes a list or may be repeated is a TOML array with one value per string: `spec = ["SPEC 15.hot-reload", "C4"]`. Strings are taken exactly as written. An empty string or array is an error, except for an empty string in `stdout` and `stderr`, which expects an empty line.

A single-file `check-pass` or `compile-fail` test is checked as a **library module**: it needs no `main`. A `run-pass`, `run-trap`, or `warn` test is run, so it needs one.

### 4.2 Where Directives Are Allowed

| Directives | Kinds |
| :--- | :--- |
| `kind`, `spec`, `since`, `until`, `targets`, `ignore` | every kind |
| `fragment` | every kind, in single-file `.ath` tests |
| `modules`, `capabilities` | every kind except `fmt` |
| `host` | every kind except `fmt`, `test-pass`, and `test-fail` |
| `release` | every kind except `fmt` and `bytecode-reject` |
| `check-warnings` | every kind except `fmt`, `bytecode-reject`, and `warn` |
| `hash-seed`, `fuel-limit`, `fuel-policy`, `memory-limit` | `run-pass`, `run-trap`, `warn`, `test-pass`, `test-fail` |
| `stdout`, `stdout-file`, `exit`, `args`, `host-script` | `run-pass`, `run-trap`, `warn` |
| `stderr` | `run-pass`, `warn` |
| `trap` | `run-trap`, where it is required |
| `reject` | `bytecode-reject`, where it is required |
| `roundtrip` | `run-pass`, `run-trap`, in `.athasm` files |
| `fuel`, `memory-peak`, `fuel-trace`, `suspend-points` | `run-pass`, `run-trap`, in `determinism/` (Section 9) |

- **`.athasm` files:** a `bytecode-reject` test is always an `.athasm` file. The only other kinds allowed in an `.athasm` file are `run-pass` and `run-trap`. `release` and `check-warnings` are not allowed there, because the compiler does not run.
- **Multi-module tests** (Section 6) follow the same table. They cannot be of kind `fmt` or `bytecode-reject`, and cannot use `suspend-points`, whose lines refer to a single file.
- **Host scripts:** `host-script` requires `host: conformance`.
- **Sibling files:** `stdout-file`, `fuel-trace`, and `host-script` give the name of an existing file, without a directory. The file is in the directory of the test file or, for a multi-module test, next to `conformance.toml`.

A test that breaks one of these rules is an error of the runner.

### 4.3 Expected Output

- Output comparison is byte-exact after normalizing line endings to `LF`. A final newline is expected after every line, as `print` produces.
- `stdout` directives and `stdout-file` are mutually exclusive.
- For a `run-trap` test, stdout must match what was printed before the trap, and stderr is not compared (it contains the trace, whose format is not normative).

---

## 5. Inline Diagnostic Annotations

### 5.1 Syntax

Expected diagnostics are annotated on the line they refer to, with a `//~` comment:

| Annotation | Meaning |
| :--- | :--- |
| `//~ ERROR E3101` | An error with code `E3101` is reported on this line |
| `//~^ ERROR E3101` | … on the line above (`//~^^` two lines above, and so on) |
| `//~ ERROR E3101 @ 17` | … at column 17 of the line (1-based, in Unicode scalars) |
| `//~ WARN W0201` | A warning with code `W0201` |
| `//~ NOTE` | A note attached to an error of the same line (notes have no codes) |

Several annotations may be written on one line, separated by `//~`.

- The runner finds annotations by scanning the **text** of each line, not through the lexer, so an annotation works even inside an unterminated literal or comment (lexer tests rely on this).
- In TOML files (`athena.toml`, `conformance.toml` excluded), annotations are written `#~ ERROR E6101`, with the same rules.

### 5.2 Matching Rules

- A `compile-fail` test passes if and only if the set of reported **errors** equals the set of annotated errors (code and line, and column when given).
- Warnings are compared only in `warn` tests, and in tests that declare `//@ check-warnings: all`: the set of reported warnings must then equal the set of annotated warnings. Elsewhere, warnings are allowed, and a `WARN` annotation is an error of the runner, because it would never be checked.
- Notes are compared only when at least one `NOTE` annotation exists in the file, by line only.
- The runner reads diagnostics through `--message-format json` (`DIAGNOSTICS.md` Section 3.2).
- Messages are never compared: only codes and positions are normative (`DIAGNOSTICS.md`). Messages are written in English only; there is no translation mechanism in v1.
- **Error recovery is required:** the compiler reports every independent error of a file, not only the first. A test passes only if all of its annotated errors are reported.
- **No cascades:** an error that is only the consequence of an earlier one (a use of a name whose declaration failed, an expression whose type could not be computed) must not be reported. The compiler marks such names and expressions as erroneous and stays silent about them, so annotations list only the errors a human would fix.

### 5.3 Diagnostic Codes

Codes are defined in `DIAGNOSTICS.md`, which lists every code with its primary span. The ranges are:

| Range | Phase |
| :--- | :--- |
| `E0001`–`E0999` | Lexer (EBNF Sections 1–2) |
| `E1000`–`E1999` | Parser (EBNF Sections 3–8) |
| `E2000`–`E2999` | Resolver: names, imports, visibility, shadowing, decorators, placement of `try` / `await` / `spawn` |
| `E3000`–`E3999` | Type checker: types, inference, traits, generics, exhaustiveness, `never` |
| `E4000`–`E4999` | Access modes: readonly views, `self T`, `let` arguments, exclusivity, captures, `for let` |
| `E5000`–`E5999` | Async and tasks: coloring, async `let` parameters, `spawn` arguments |
| `E6000`–`E6999` | Modules, packages, toolchain, tests and mocks |
| `E7000`–`E7999` | Load-time errors of bundles (`BYTECODE.md` Section 13) |
| `W0001`–`W0999` | Warnings |

---

## 6. Multi-Module Tests

A test that needs several modules, packages, or a manifest is a **directory**:

```text
conformance/projects/public_get_module_state/
  conformance.toml
  athena.toml
  scripts/
    app/main.ath
    quests/registry.ath
  expected.stdout
```

A directory that holds a `conformance.toml` is one test, in `projects/` or in any other folder. Nothing inside it is a test of its own: its `.ath` files have no header, and a line that starts with `//@` (Section 4.1) in one of them is an error of the runner.

`conformance.toml` holds the directives of Section 4.1 as TOML keys, with the rules of Section 4.2, plus:

| Key | Meaning |
| :--- | :--- |
| `command` | `run`, `check`, `test`, or `build`; the values allowed and the default depend on the kind (see below) |
| `entry` | Overrides the entry module of `athena.toml` |
| `packages` | Map from package name to a local directory, standing for `athena add` without network access |
| `source` | Directory of the project when it is not the test directory, so that several tests share one project (`projects/herbier_tests` uses `../herbier`) |
| `previous` | Directory of a previous version of the project, for `athena check --previous` (hot reload checks, `E63xx`); requires the command `check` |
| `passing` | For `test-pass` and `test-fail`: qualified names of `@test` functions that must exist and pass; every other test of the project that is not in `failing` must pass too |
| `failing` | For `test-fail`, where it is required: qualified names of the `@test` functions expected to fail |

| Kind | Commands allowed | Default |
| :--- | :--- | :--- |
| `run-pass`, `run-trap`, `warn` | `run` | `run` |
| `check-pass` | `check` | `check` |
| `compile-fail` | `check`, `build`, `test`, `run` | `check` |
| `test-pass`, `test-fail` | `test` | `test` |

Inline annotations (Section 5) work in every file of the project; positions are reported with the file path relative to the test directory.

---

## 7. The Conformance Host

Tests of host interaction (`@extern`, `async` externs, tickets, cancellation, hooks, hot reload) run against a **conformance host**: a small host shipped with the runner, whose behavior is fully specified here, so that any implementation can reproduce it.

`chost` is the only host of the suite. It does not mirror the engine API of Project Aegis: tests of that API belong to the engine's own repository, which embeds Athena as any other host does.

### 7.1 Host Module

The conformance host registers the module `chost`, declared in `conformance/host_modules/chost.ath`:

```
/// A host-managed object with an integer value.
@public
@extern
class Counter:
    @public
    def value(self) -> int
    @public
    def add(let self, amount: int)

/// Creates a host object; `destroy` makes its handles stale.
@public
@extern
def make_counter(start: int) -> Counter

@public
@extern
def destroy(counter: Counter)

/// Asks the scripted host for an integer; completes when the host script answers.
@public
@extern
async def ask(prompt: str) -> int

/// Records an event in the host log, printed to stdout as "host: <text>".
@public
@extern
def log(text: str)

/// Calls back into the script: invokes the hook `name` with the integer `value`.
@public
@extern
def call_hook(name: str, value: int) -> int
```

Declared costs: every function costs the base 10 of `C(extern)` plus 0.

### 7.2 Test Clock and Scheduler

Under the conformance host, the time source is a manual clock. The runner drives the VM in **ticks**: each tick calls `vm.run_tasks` with the test's fuel budget, then processes the next step of the host script. The run ends when no task is runnable and the host script is exhausted.

### 7.3 Host Scripts

A host script is a text file, one step per line, applied in order:

| Step | Effect |
| :--- | :--- |
| `answer <prompt> <value>` | Completes the oldest pending `ask(prompt)` with `value` |
| `advance <seconds>` | Advances the clock |
| `tick` | Runs one scheduler pass without other action |
| `hook <name> <value>` | Calls the `@public` hook `name(value: int)` from the host |
| `destroy-all` | Destroys every host `Counter` |
| `reload <dir>` | Hot-reloads the modules found in `<dir>` (relative to the test) |
| `expect-cancelled <prompt>` | Checks that a `TicketCancelled` event was emitted for the pending `ask(prompt)` |

A script that ends while an `ask` is still pending, or an `answer` with no matching pending `ask`, fails the test.

A test whose host script uses `reload` must be a multi-module test (Section 6), so that the modules of `<dir>` are not taken for tests.

### 7.4 Mocks for Tests of `@test`

Tests of `testing/` use ordinary `.mock.ath` files placed next to their host module declarations (SPEC Section 16), not the conformance host.

A `.mock.ath` file is never a test. `name.mock.ath` without a `name.ath` in the same directory is an error of the runner.

---

## 8. Formatter Tests

A formatter test is a pair of files: `name.ath` (input) and `name.formatted.ath` (expected output). The test passes if:

1. `athena fmt` turns `name.ath` into exactly `name.formatted.ath`;
2. `athena fmt` leaves `name.formatted.ath` unchanged (idempotence);
3. both files compile to identical bytecode, apart from the position table (the formatter never changes meaning).

The header of `name.ath` declares `kind: fmt`. `name.formatted.ath` is never a test of its own, although it starts with the same header, which the formatter keeps (`STYLE.md` Section 6). A `fmt` test without its `.formatted.ath` file is an error of the runner, and so is a `.formatted.ath` file whose `name.ath` is missing or is not a `fmt` test.

The formatting rules are those of `STYLE.md`, Part A.

---

## 9. Determinism Tests

Tests in `determinism/` pin exact resource consumption. They are `run-pass` or `run-trap` tests. Each must declare `fuel` and may declare the three other directives. None may declare `targets`, because they always run on both:

| Directive | Meaning |
| :--- | :--- |
| `fuel` | Exact fuel consumed by the whole run |
| `memory-peak` | Exact peak of live estimated bytes during the whole run (`BYTECODE.md` Section 9) |
| `fuel-trace` | Sibling file giving the fuel counter at the entry of each traced call |
| `suspend-points` | Lines where running out of fuel suspended a task |

**Fuel trace:** the file holds one line per call, in execution order: the qualified name of the function, a space, and the fuel consumed since the start of the run, before the first instruction of the function. A function is traced if its name appears in the file, so every call of a listed function must be listed.

```text
fuel_trace_calls.step 14
fuel_trace_calls.step 41
fuel_trace_calls.finish 68
```

**Suspension points:** the directive requires `fuel-policy: yield` and `fuel-limit`. It lists the lines of the test file in ascending order; a line is repeated as many times as a task was suspended there. Suspensions with another cause (`await`, `sleep`, `join`) are not listed.

The runner executes every determinism test on the native target **and** on `wasm32`, and compares stdout, fuel, memory peak, traces, and suspension points between the two. A difference fails the test even if both match the directives.

Fuel, memory peaks, traces, and suspension points are checked **only** in `determinism/`. The `fuel`, `memory-peak`, `fuel-trace`, and `suspend-points` directives are an error of the runner in any other folder. A change of cost therefore rewrites only the determinism tests, and functional tests pass on an implementation whose cost model is not complete yet. Tests elsewhere may still use `fuel-limit` and `memory-limit` to provoke `FuelExhausted` or `OutOfMemory`, with limits chosen far from the exact values.

---

## 10. Bytecode Tests

Tests in `bytecode/` are written in the textual assembly form `.athasm` (`BYTECODE.md` Section 16). The runner assembles them with `athena asm`, which never verifies, so malformed bundles can be built on purpose. Section 4.2 gives the kinds and directives allowed in these files. They serve three purposes:

| Purpose | Kind | Example |
| :--- | :--- | :--- |
| Loader and verifier | `bytecode-reject` with a `reject` directive naming the `E7xxx` code | a backward `Jump`, a stack height mismatch, an unknown opcode written with `.bytes` |
| VM without compiler | `run-pass`, `run-trap` | opcode semantics, traps, and builtins tested before the compiler exists |
| Round trip | `run-pass` or `run-trap` with `//@ roundtrip: true` | `athena disasm` then `athena asm` must give back the same bytes |

```text
//@ kind: bytecode-reject
//@ spec: BYTECODE 13
//@ reject: E7203
// A backward jump that is not a LoopBack.
module test.bad_jump

function main locals=0 stack=1
top:
    PushTrue
    JumpIfTrue top
    ReturnVoid
```

The runner also disassembles and reassembles every bundle the compiler produces during the suite, and fails the test that produced it if the round trip changes a byte.

---

## 11. The Test Runner

### 11.1 Command

```bash
athena-conformance [--impl <path-to-athena>] [--milestone <n>] [--filter <pattern>] [--spec <ref>] [--kind <kind>] [--target native|wasm32|both] [--report json|junit|text]
athena-conformance --coverage
```

- `--milestone` selects the tests required by milestone `n` and by every earlier one (Section 11.3).
- `--filter` selects tests by path pattern, `--spec` by covered reference, `--kind` by test kind. A reference also selects everything below it, component by component: `--spec "SPEC 1"` runs the tests covering `SPEC 1` and `SPEC 1.hooks`, not those covering `SPEC 10`.
- Selection options combine: a test runs only if every given option selects it.
- `--coverage` runs no test and needs no implementation: it reads the headers of the tests and prints the coverage report (Section 12).
- The runner invokes the implementation only through its public commands (`athena run`, `check`, `test`, `fmt`, `build`, `asm`, `disasm`) and the embedding API for the conformance host, so any implementation can be tested.

### 11.2 Results

| Result | Meaning |
| :--- | :--- |
| `pass` | Every expectation matched |
| `fail` | At least one expectation did not match; the report shows each difference |
| `ignored` | The test declares `ignore`, is a `fragment` run outside of parse-only mode, or is outside its `since` / `until` range |
| `error` | The test itself is malformed (unknown, misplaced, or repeated directive, invalid value, missing `kind` or `spec`, missing sibling or companion file) |

The runner exits with code 0 only if no test fails or errors. A run reports the totals per folder and per specification reference.

### 11.3 Milestone Filters

`conformance/milestones.toml` maps each milestone of `ROADMAP.md` to the folders and references it must pass, so that `athena-conformance --milestone 2` checks progress against the plan. The format of `milestones.toml` is given in `ROADMAP.md` Section 6.

A milestone may also run a folder in **parse-only** mode (used by milestone 1 on `spec_examples/` and `tutorial/`). The runner then calls `athena check <file> --parse-only --message-format json` on each `.ath` file (SPEC Section 1). The test passes if the exit code is 0 and no error is reported, whatever its kind: annotations, expected output, and `fragment` have no effect in this mode. `ignore`, `since`, and `until` still apply.

---

## 12. Coverage of the Specification

### 12.1 Rule Identifiers

Every normative rule of `SPEC.md`, `STDLIB.md`, `BYTECODE.md`, and `EBNF.md` has an identifier, written `<DOCUMENT> <section>` or `<DOCUMENT> <section>.<label>`:

- The **document** is the file name without its extension. Rules of `DIAGNOSTICS.md`, `SECURITY.md`, `STYLE.md`, and this document may also be listed, when a test needs to refer to them.
- The **section** is a section number (`BYTECODE 7.3`), or a module name for the modules of `STDLIB.md` (`STDLIB std.json`).
- The **label** names one rule when a section holds several, in lowercase words separated by hyphens (`SPEC 4.no-shadowing`, `SPEC 8.add-assign`). Sections without a number are also named by a label (`STDLIB conventions.failure-model`).

An identifier never extends another one: if `SPEC 4.comptime` is a rule, `SPEC 4` is a section, not a rule.

### 12.2 `rules.toml`

`conformance/rules.toml` lists every rule and every review decision:

```toml
[[rule]]
id = "SPEC 4.no-shadowing"
rejects = true
description = "A binding cannot reuse the name of a visible binding."

[[decision]]
id = "B6"
description = "Shadowing is checked against visible bindings only; sibling blocks may reuse a name."
```

| Table | Key | Meaning |
| :--- | :--- | :--- |
| `[[rule]]` | `id` | Identifier of the rule (Section 12.1) |
| `[[rule]]` | `rejects` | `true` if the rule makes the compiler, the loader, or the VM reject something |
| `[[rule]]` | `description` | The rule in one line; the document remains the reference |
| `[[decision]]` | `id` | Identifier of a review decision (`A1`, `B14`, `E9`) |
| `[[decision]]` | `description` | The change it made, in one line |

Every key is required, and no identifier may appear twice. The review decisions are those named in the "Changes since" sections at the top of `SPEC.md` and `STDLIB.md`; some numbers are not used.

### 12.3 References

Every test declares what it covers with `//@ spec:`. A reference is one of:

- a **rule**, which the test covers;
- a **section** that holds rules (`SPEC 4`), for a test about a whole topic. It counts in the totals of the section, but covers none of its rules;
- a **review decision**, for information.

### 12.4 Coverage Report

A `compile-fail`, `run-trap`, or `bytecode-reject` test is **negative**; a test of any other kind is **positive**. A test that declares `ignore` or `fragment`, or that is outside its version range, covers nothing.

`athena-conformance --coverage` lists every rule with its positive and negative tests, and flags:

- rules with no test;
- rules with no positive test;
- rules marked `rejects` with no negative test;
- references that name no rule, section, or decision of `rules.toml`.

Review decisions are listed with the tests that cite them, and are never flagged. The command exits with code 1 if `rules.toml` is invalid or if a reference is unknown, and 0 otherwise: missing tests are reported, but are not a failure of the command.

---

## 13. Versioning and Conformance Claims

- The suite is versioned with the documents it tests. A suite release states the versions it covers: `SPEC 1.10`, `STDLIB 1.4`, `BYTECODE 1.0`, `EBNF 1.7`.
- A test whose expectation changes in a later language version gets a `since` directive with the new version; the old file is kept with an `until` directive (last version where it holds) as long as that version is supported.
- An implementation **conforms** to a set of versions if it passes every non-ignored test of the matching suite release, on both native and `wasm32` targets. Partial conformance is stated per milestone: "passes milestone 3 of suite 1.7".

---

## 14. Examples

### 14.1 `run-pass`

```
//@ kind: run-pass
//@ spec: SPEC 4.no-shadowing, B6
//@ stdout: loot: 3
//@ stdout: shop: 2

def main():
    const loot: List[int] = [1, 2, 3]
    const shop: List[int] = [4, 5]
    let total = 0
    for item in loot:
        total += 1
    print(f"loot: {total}")
    total = 0
    for item in shop:          // same name in a sibling block
        total += 1
    print(f"shop: {total}")
```

### 14.2 `compile-fail`

```
//@ kind: compile-fail
//@ spec: SPEC 8.add-assign, C3

struct V2:
    @public
    attr x: float = 0.0

    impl Add[V2, V2]:
        def add(self, rhs: V2) -> V2:
            return V2(x = self.x + rhs.x)

def main():
    let a = V2(x = 1.0)
    a += V2(x = 2.0)           //~ ERROR E3201
    a = a + V2(x = 2.0)        // valid: explicit rebinding
```

### 14.3 `run-trap`

```
//@ kind: run-trap
//@ spec: SPEC 0.overflow
//@ trap: IntegerOverflow @ 9
//@ stdout: before

def main():
    print("before")
    const big = int.MAX
    print(big + 1)
```

### 14.4 Conformance Host

```
//@ kind: run-pass
//@ spec: SPEC 13.cancellation, B25
//@ host: conformance
//@ host-script: timeout_cancels_ask.script
//@ stdout: timed out

from chost import ask
from std.time import with_timeout

async def main():
    const answer = await with_timeout(5.0, async fn(): await ask("vote"))
    if answer.is_none():
        print("timed out")
```

With `timeout_cancels_ask.script`:

```text
advance 6.0
expect-cancelled vote
```

---

## 15. Decisions

1. Directives use `//@ key: value`; inline diagnostics use `//~` (as in the Rust compiler's test suite). Both are ordinary comments to Athena and to `.athasm`.
2. Only diagnostic **codes and positions** are checked, never messages. Messages are in English only.
3. Every test must declare at least one `spec` reference; unknown directives fail the run. The header has one strict form, and each directive is allowed only where it has an effect, so that no check is silently skipped.
4. Exact fuel, memory peaks, traces, and suspension points are checked only in `determinism/`, on both targets.
5. Error recovery is required in v1: every independent error is reported, cascades never are.
6. The conformance host `chost`, driven by host scripts, is the only host of the suite; Aegis engine tests live in the engine's repository.
7. Multi-module tests are directories with a `conformance.toml`, which follows the same rules as a header.
8. Hand-written bundles use `.athasm` (`BYTECODE.md` Section 16), both for verifier tests and for testing the VM before the compiler exists; disassembly round trips are checked on every compiled bundle.
9. Diagnostic code ranges are fixed per compiler phase; every code is defined in `DIAGNOSTICS.md`.