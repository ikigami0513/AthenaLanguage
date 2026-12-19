# Athena Tickets (`TICKETS.md`)

Small tickets that break down the milestones of `ROADMAP.md`. Only the current milestone is detailed; later milestones keep one line each until they start. The format and the workflow are described in `CLAUDE.md` Sections 1 and 3.

---

## Milestone 0 — Repository, runner, and corpus

Decisions taken when the milestone was planned:

- **License:** `MIT OR Apache-2.0` for every crate of the workspace. Project Aegis, which embeds Athena, stays private and lives in its own repository.
- **Toolchain:** pinned to Rust `1.98` in `rust-toolchain.toml`; moving to a newer version is a ticket of its own.
- **Lints:** `unsafe_code = "forbid"` and `missing_docs = "warn"` for the whole workspace. The four core crates (`athena-syntax`, `athena-compiler`, `athena-vm`, `athena-std`) also deny `clippy::unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented`, `unreachable`, and `arithmetic_side_effects`.
- **Crate graph:** `athena-compiler` → `athena-syntax`, `athena-vm`; `athena-std` → `athena-vm`; `athena-cli` → syntax, compiler, vm, std. `athena-derive` and `athena-conformance` have no internal dependency until milestone 8.
- **Stub:** until the toolchain exists, `athena` fails every command with exit code 70, a code no test expects.
- **CI:** GitHub Actions, on Linux, with native and `wasm32` builds.
- **Runner dependencies:** `serde`, `toml`, and `serde_json`, in `athena-conformance` only. Argument parsing, `--filter` globs, process timeouts, and JUnit output are written by hand.
- **Fragments:** completing the 72 examples marked `//@ fragment: true` is postponed to the start of milestone 3.

### T-0001 — Workspace skeleton
- **Status:** done
- **Depends on:** —
- **Scope:** Root `Cargo.toml` with the seven crates of `docs/EMBEDDING.md` Section 1 under `crates/`, empty but documented, with their internal dependencies. `rust-toolchain.toml`, `clippy.toml`, `.gitignore`, license files. The `athena` binary is a stub that fails every command.
- **Done when:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass; `cargo build --target wasm32-unknown-unknown` passes for the four core crates; the stub's integration test checks exit code 70 and `--version`.
- **Notes:** internal dependencies go through `[workspace.dependencies]` (`athena-vm.workspace = true`). Workspace lints live in `[workspace.lints.rust]`; the anti-panic clippy lints are `#![deny(...)]` attributes in the four core crates, because a crate that inherits workspace lints cannot add its own in `Cargo.toml`. `clippy.toml` allows `unwrap`, `expect`, indexing, and `panic` in tests; `arithmetic_side_effects` has no such option, so test modules of the core crates need `#[allow(clippy::arithmetic_side_effects)]` when they do arithmetic. The `athena` binary is in the `athena-cli` crate (`[[bin]] name = "athena"`); its integration test is `crates/athena-cli/tests/stub.rs`.

### T-0002 — Continuous integration
- **Status:** done
- **Depends on:** T-0001
- **Scope:** GitHub Actions workflow running `fmt --check`, `clippy -D warnings`, `test --workspace`, and the `wasm32` build of the four core crates, on every push and pull request.
- **Done when:** the workflow is green on `main`.
- **Notes:** three independent jobs (`lint`, `test`, `wasm`) in `.github/workflows/ci.yml`. The toolchain comes from `rust-toolchain.toml` through `rustup toolchain install`. Actions are pinned by commit SHA, with the version in a comment. No cache while the workspace has no external dependency; to reconsider in T-0007.

### T-0003 — Supply-chain checks
- **Status:** done
- **Depends on:** T-0002
- **Scope:** `deny.toml` (allowed licenses, sources, duplicate versions, advisories) and CI jobs running `cargo deny check` and `cargo audit` (`SECURITY.md` Section 6.5).
- **Done when:** both jobs are green.
- **Notes:** separate workflow `.github/workflows/supply-chain.yml` (push, pull request, weekly, manual), so that the schedule does not run the jobs of `ci.yml`. Prebuilt binaries of cargo-deny and cargo-audit, pinned by version and SHA-256; updating them is manual. `cargo deny check` applies the whole policy; `cargo audit` is a second net that fails on vulnerabilities only. Exceptions go in `deny.toml` with a reason; an ignored vulnerability also goes in `.cargo/audit.toml`. Only `MIT` and `Apache-2.0` are allowed until a dependency needs more; `serde_derive` (T-0007) will need `Unicode-3.0`.

### T-0004 — Document changes for the runner
- **Status:** done
- **Depends on:** —
- **Scope:** Documents only, no code. D1: add `until`, `check-warnings`, `memory-peak`, `fuel-trace`, and `suspend-points` to the directive table of `docs/CONFORMANCE.md` Section 4.1. D2: add `--milestone` and `--coverage` to the synopsis of Section 11.1. D3: define `athena check --parse-only` (`docs/SPEC.md` command table, `docs/CONFORMANCE.md` Section 11.3, `ROADMAP.md` Section 6) as the command of the parse-only mode. D4: define `conformance/rules.toml` (one `[[rule]]` per rule: `id`, `rejects`, one-line description) in `docs/CONFORMANCE.md` Section 12.
- **Done when:** the documents are changed and validated by the user.
- **Notes:** `SPEC.md` becomes v1.10 (toolchain only). `athena check` gains `[path]`, `--parse-only`, and exit codes 0 / 1. Review decisions go in a `[[decision]]` table of `rules.toml`, separate from `[[rule]]`: they can be cited but need no test of their own. A rule identifier is never a prefix of another one; a test that cites a whole section covers none of its rules. A test outside its `since` / `until` range, or marked `fragment`, is `ignored`. Open for milestone 8: how the exact peak of live bytes is measured independently of GC timing (`memory-peak`), and `#[athena::extern_class]` in `docs/EMBEDDING.md` Sections 5.3 and 17 names a crate `athena` that does not exist.

### T-0005 — Runner: directive values
- **Status:** done
- **Depends on:** T-0001, T-0004
- **Scope:** The typed values of the directives, in `athena-conformance`: test kinds, versions compared number by number, references of `spec` (form only), expected traps, and load error codes.
- **Done when:** unit tests cover every test kind, every trap kind of `docs/SPEC.md` Section 15, every form of reference of `docs/CONFORMANCE.md` Section 12.1, and the malformed values.
- **Notes:** the original ticket (discovery and directives) was split into T-0005 and T-0021 to T-0024. Trap kinds are a closed list, so that a typo is an error; a new trap kind needs a line in `value.rs`. `SpecRef` does not tell a rule from a section: only `rules.toml` does (T-0014).

### T-0021 — Document changes for test headers
- **Status:** done
- **Depends on:** T-0004
- **Scope:** Documents only, no code. Define in `docs/CONFORMANCE.md` Section 4 the exact form of the header and the kinds that allow each directive; state in Sections 7 and 8 the rules on companion files.
- **Done when:** the documents are changed and validated by the user.
- **Notes:** decisions taken while planning T-0005:
  - The header starts at line 1 and is not interrupted; a later line that starts with `//@` is an error. Only `stdout` and `stderr` may be repeated. One space is removed after the colon of `stdout` and `stderr`, and the rest is kept as is; an empty value expects an empty line. Any other empty value is an error.
  - `stdout`, `stdout-file`, `exit`, `args`: `run-pass`, `warn`, `run-trap`. `stderr`: `run-pass`, `warn`. `trap`: `run-trap`, required. `reject`: `bytecode-reject`, required. `roundtrip`: `run-pass` and `run-trap`, in `.athasm` files. `hash-seed`, `fuel-limit`, `fuel-policy`, `memory-limit`: `run-pass`, `run-trap`, `warn`, `test-pass`, `test-fail`. `modules`, `capabilities`: every kind except `fmt`. `release`: every kind except `fmt` and `bytecode-reject`. `fragment`: every kind, in `.ath` files. `kind`, `spec`, `since`, `until`, `targets`, `ignore`: every kind.
  - `bytecode-reject` needs an `.athasm` file, which allows no other kind than `bytecode-reject`, `run-pass`, and `run-trap`. `host-script` needs `host: conformance`. A `determinism/` test cannot restrict `targets`. A `test-fail` test must be a project, because only `conformance.toml` has `failing`.
  - `stdout-file`, `fuel-trace`, and `host-script` name an existing sibling file. A test whose host script uses `reload` must be a project. `.formatted.ath` and `.mock.ath` files are never tests; one without its companion file is an error.
  - Added during the ticket: `host` is not allowed in `test-pass` and `test-fail`, nor `host-script`, because these tests use mocks (Section 7.4). `release` and `check-warnings` are not allowed in `.athasm` files. An indented `//@`, or one in a file of a project, is an error. In a project, the line of `trap` is in the file of the entry module, and `suspend-points` is not allowed. The default of `command` depends on the kind. The reason of `targets` is a comment that the runner does not check.
  - The rules are in Sections 4.1, 4.2 (new; the former 4.2 is now 4.3), 6, 7.3, 7.4, 8, and 9. `CONFORMANCE.md` and `STYLE.md` stay at version 1.0. `STYLE.md` Section 6 now keeps `//@` and `//~` comments as written, which `athena fmt` would otherwise have broken.

### T-0022 — Runner: raw test headers
- **Status:** done
- **Depends on:** T-0005, T-0021
- **Scope:** Read the `//@` header of a file into raw directives (key, values, line), a form shared with `conformance.toml` (T-0007). Every error of form or position is reported, with its line: unknown, malformed, indented, or late directive.
- **Done when:** unit tests cover every directive of `docs/CONFORMANCE.md` Section 4.1, each malformation, several errors in one header, `CR LF` line endings, and a byte order mark.
- **Notes:** the original ticket was split into T-0022, T-0025, and T-0026.
  - A malformed or indented directive does not end the header. A late directive gives one error, and its key is not read.
  - `RawDirective` keeps empty values; T-0026 rejects them, so that the rule is written once for headers and TOML.
  - Misplaced directives: T-0022 checks the position in the text, T-0026 what depends on one key only (value, repetition, missing `kind` or `spec`), T-0023 what depends on the kind, the folder, the extension, or another directive.
  - `targets` takes a single value, because naming both targets is the default (`docs/CONFORMANCE.md` Section 4.1).
  - `read_header` takes decoded text; reading the file and invalid UTF-8 belong to T-0024. `stray_directives` is for the files of a project (T-0007).

### T-0025 — Runner: remaining directive values
- **Status:** done
- **Depends on:** T-0022
- **Scope:** The typed values that T-0005 left out, in `value.rs` or a sibling module: fuel policy, target, host, capability changes, module paths, names of sibling files, booleans, exit codes (`0..=255`), line numbers, and 64-bit integers.
- **Done when:** unit tests cover every value and its malformed forms.
- **Notes:**
  - Capabilities are a closed list, `std.reflect` and `std.reflect.private` (`docs/BYTECODE.md`, `required_capabilities`), so that a typo is an error.
  - Integers are unsigned 64-bit numbers in plain decimal; `docs/CONFORMANCE.md` Section 4.1 now says so.
  - Numbers and booleans are read by functions of `value.rs`, because the standard `FromStr` accepts `+7` and `007`; the other types are in `options.rs`.
  - `ModulePath` checks the form only: keywords are accepted. `SiblingFile` also rejects `\` and `:`, so that a test means the same on every platform.

### T-0026 — Runner: typed directives
- **Status:** todo
- **Depends on:** T-0025
- **Scope:** Build the typed `Directives` from raw directives, whether they come from a header or from `conformance.toml`. Every error is reported, with its line: invalid or empty value, repeated directive, missing `kind` or `spec`.
- **Done when:** unit tests cover every directive, each error, and several errors in one test.
- **Notes:** `Directives` has no default values and keeps the line of each key that is present, because T-0023 must tell `release: false` from no `release`. Defaults are applied in `TestCase`. The ascending order of `suspend-points` is checked here, because it depends on one key only.

### T-0023 — Runner: consistency of a test
- **Status:** todo
- **Depends on:** T-0026
- **Scope:** The `TestCase` model and the rules between directives (`docs/CONFORMANCE.md` Sections 4.2 and 9): kinds, folder, and file extension allowed for each directive, required directives, `host-script` without `host: conformance`, `since` later than `until`, `stdout` together with `stdout-file`, and the rules of `determinism/`.
- **Done when:** unit tests cover every rule.
- **Notes:** to decide in the plan: `docs/CONFORMANCE.md` does not say whether `capabilities: std.reflect` replaces the standalone set or is added to it. The standalone set already has both capabilities, so adding one would have no effect.

### T-0024 — Runner: test discovery
- **Status:** todo
- **Depends on:** T-0023
- **Scope:** Walk the suite in a deterministic order (relative paths with `/`, in byte order): `.ath` and `.athasm` files, and directories with a `conformance.toml`, which are located but not read. Check file names, sibling files, and the companions of `.formatted.ath` and `.mock.ath` files. Symbolic links are errors; other extensions are ignored.
- **Done when:** unit tests pass on small temporary trees, and the corpus gives 259 single-file tests without error and 18 projects.
- **Notes:** the 18 projects are 16 negative projects, `herbier`, and `herbier_tests`; both README files were fixed in T-0021.

### T-0006 — Runner: inline annotations
- **Status:** todo
- **Depends on:** T-0024
- **Scope:** Parse `//~ ERROR`, `WARN`, and `NOTE` annotations with `^` offsets, `@ column`, and several annotations per line, from the raw text of each line; `#~` in TOML files other than `conformance.toml` (`docs/CONFORMANCE.md` Section 5.1).
- **Done when:** unit tests cover each form, including annotations inside unterminated literals.
- **Notes:**

### T-0007 — Runner: multi-module tests
- **Status:** todo
- **Depends on:** T-0006
- **Scope:** Parse `conformance.toml` (directives as keys, plus `command`, `entry`, `packages`, `source`, `previous`, `passing`, `failing`) into the same `TestCase` model; collect annotations from every file of the project (`docs/CONFORMANCE.md` Section 6). Adds `serde` and `toml`.
- **Done when:** unit tests pass and every `conformance.toml` of the corpus is read without error.
- **Notes:** the commands allowed for each kind and their defaults are in `docs/CONFORMANCE.md` Section 6. A line that starts with `//@` in an `.ath` file of a project is an error. `neg_e6303_discriminant_removed`, which wrote two references in one string, was fixed in T-0021.

### T-0008 — Runner: selection and milestones
- **Status:** todo
- **Depends on:** T-0007
- **Scope:** Command-line parsing; `--filter` (glob), `--spec`, `--kind`, `--milestone` with `conformance/milestones.toml` (cumulative milestones, `kinds`, `specs`, `also`, `targets`; `ROADMAP.md` Section 6).
- **Done when:** unit tests cover each option and the cumulative selection.
- **Notes:** milestone 10 selects the whole `projects/` folder, including the hot reload tests that belong to milestone 11; `milestones.toml` needs a way to leave them out.

### T-0009 — Runner: running programs
- **Status:** todo
- **Depends on:** T-0008, T-0020
- **Scope:** Invoke the implementation given by `--impl` with a timeout, capture stdout, stderr, and the exit code, normalize line endings, and compare for `run-pass`, `run-trap`, and `check-pass`, with `exit`, `args`, `hash-seed`, limits, `ignore`, and `fragment`.
- **Done when:** unit and integration tests pass.
- **Notes:** blocked by T-0020: no public command runs a single file or a bundle, or sets limits.

### T-0010 — Runner: diagnostics
- **Status:** todo
- **Depends on:** T-0009
- **Scope:** Read the JSON Lines diagnostics of `docs/DIAGNOSTICS.md` Section 3.2 and apply the matching rules of `docs/CONFORMANCE.md` Section 5.2 (`compile-fail`, `warn`, `check-warnings`, notes); parse-only mode. Adds `serde_json`.
- **Done when:** unit tests cover each matching rule.
- **Notes:**

### T-0011 — Runner: remaining kinds
- **Status:** todo
- **Depends on:** T-0010
- **Scope:** `bytecode-reject`, `roundtrip` (`athena asm` / `disasm`), `test-pass` / `test-fail`, and `fmt`. Determinism tests and `host: conformance` are reported as `error` (unsupported) until milestones 2 and 8.
- **Done when:** unit tests pass.
- **Notes:**

### T-0012 — Runner: reports
- **Status:** todo
- **Depends on:** T-0011
- **Scope:** `--report text|json|junit`, totals per folder and per specification reference, exit code 0 only when no test fails or errors (`docs/CONFORMANCE.md` Section 11.2).
- **Done when:** unit tests check each report format.
- **Notes:**

### T-0013 — Runner: fake implementations
- **Status:** todo
- **Depends on:** T-0012
- **Scope:** A `fake-athena` binary with the modes `fail-all`, `oracle` (reads the expectations and answers them exactly), and `off-by-one` (answers each one slightly wrong), plus a small fixture corpus covering every kind.
- **Done when:** the runner reports 100 % pass with `oracle` and 100 % fail with the two other modes.
- **Notes:**

### T-0014 — Coverage report
- **Status:** todo
- **Depends on:** T-0012
- **Scope:** Read `conformance/rules.toml` (format of T-0004) and implement `--coverage`: each rule with its positive and negative tests, rules with no test, rejection rules with no negative test, tests that refer to an unknown rule (`docs/CONFORMANCE.md` Section 12).
- **Done when:** unit tests pass on a small fixture rule list.
- **Notes:**

### T-0015 — Rule identifiers: EBNF and BYTECODE
- **Status:** todo
- **Depends on:** T-0014
- **Scope:** List in `conformance/rules.toml` every normative rule of `docs/EBNF.md` and `docs/BYTECODE.md`.
- **Done when:** `--coverage` lists them.
- **Notes:**

### T-0016 — Rule identifiers: SPEC Sections 0–7
- **Status:** todo
- **Depends on:** T-0015
- **Scope:** Same, for `docs/SPEC.md` Sections 0 to 7.
- **Done when:** `--coverage` lists them.
- **Notes:**

### T-0017 — Rule identifiers: SPEC Sections 8–16 and decisions
- **Status:** todo
- **Depends on:** T-0016
- **Scope:** Same, for `docs/SPEC.md` Sections 8 to 16 and the review decisions A1 to E9.
- **Done when:** `--coverage` lists them.
- **Notes:** review decisions are `[[decision]]` entries (`id`, `description`), not `[[rule]]` entries. A18, A20, A22, A33, and A48 do not exist.

### T-0018 — Rule identifiers: STDLIB
- **Status:** todo
- **Depends on:** T-0017
- **Scope:** Same, for `docs/STDLIB.md`.
- **Done when:** `--coverage` lists them.
- **Notes:**

### T-0020 — Document changes for running tests
- **Status:** todo
- **Depends on:** T-0004
- **Scope:** Documents only, no code; to do before T-0009. Define how the runner, through public commands only, runs a single `.ath` file and an `.athc` bundle, applies `fuel-limit`, `fuel-policy`, `memory-limit`, `modules`, `capabilities`, and `release`, and reads the kind and line of a trap (the trace has no normative format). Define the exit code of the other commands on a compile error.
- **Done when:** the documents are changed and validated by the user.
- **Notes:** found while planning T-0004. Also define how the runner separates the standard error of the program from the warnings of the compiler: `stderr` is expected to be empty by default, and `athena run` writes both to the same stream (found in T-0021).

### T-0019 — Milestone 0 exit
- **Status:** todo
- **Depends on:** T-0013, T-0018
- **Scope:** Run the whole corpus against the stub `athena` and fix the malformed tests the runner reports.
- **Done when:** no test is reported as `error`, every test is `fail` or `ignored`, and `--coverage` lists every rule.
- **Notes:**

---

## Later milestones

- **Milestone 1 — Lexer and parser:** `lexical/`, `syntax/`, parse-only mode on `spec_examples/` and `tutorial/`. To settle first: 11 tests of `syntax/` expect `E22xx` / `E23xx` codes, which only the resolver of milestone 3 reports.
- **Milestone 2 — Bytecode, VM core, and `.athasm`:** `bytecode/`, native and `wasm32`.
- **Milestone 3 — Resolver and type checker:** starts by completing the fragments of `spec_examples/` and `tutorial/` (postponed from milestone 0); `README.md` and `conformance/README.md` still place this work in milestone 0.
- **Milestone 4 — Code generation and `athena run`.**
- **Milestone 5 — Values, collections, and access modes.**
- **Milestone 6 — Classes, traits, closures, and the GC.**
- **Milestone 7 — Coroutines, tasks, and generators.**
- **Milestone 8 — Embedding API, conformance host, and determinism.**
- **Milestone 9 — Standard library, decorators, and reflection.**
- **Milestone 10 — Testing, formatter, and packages.**
- **Milestone 11 — Hot reload.**
- **Milestone 12 — Release 1.0.**
