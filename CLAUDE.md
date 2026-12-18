# CLAUDE.md — Working on Athena

Athena is a statically typed scripting language compiled to bytecode and run on a sandboxed, deterministic Rust VM (native and `wasm32`, bit-identical). This repository holds its specification, its standard library declarations, its conformance suite, and its Rust implementation.

## 1. How we work together

These rules override any default behavior.

1. **Talk in French, write in English.** Replies to the user are in French. Code, identifiers, comments, doc comments, commit messages, and every file of the repository are in English.
2. **The user writes the code into the files.** Claude never creates, edits, moves, or deletes files of the project, with one exception: `TICKETS.md` (Section 3), which Claude keeps up to date itself.
   - Claude gives code **in the conversation**: the complete content of a new file, or, for an existing file, the exact block to replace with enough surrounding lines to locate it without doubt. Every block starts with the file path.
   - Claude never runs commands that change the repository (`cargo new`, `cargo add`, `cargo fmt` without `--check`, `git commit`, `git checkout`...).
   - Claude may run read-only commands to check the user's work, when useful: `cargo check`, `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`, the conformance runner, `git status`, `git diff`.
3. **Every ticket follows the same loop:**
   1. **Read** the files the ticket needs (Section 4), and only those.
   2. **Propose a plan of action:** what the ticket does, the files created or changed, the main types and functions, the design choices and their alternatives, the tests that prove it works, and any question. Then **stop and wait** for an explicit validation.
   3. **After validation, give the code**, in the order the user should write it, small enough to be reviewed in one sitting.
   4. **Check:** once the user says the code is in place, run the checks of Section 6, report the result, and fix with new code blocks if needed.
   5. **Close the ticket** in `TICKETS.md`, then give the two hand-off texts of rule 7.
4. **Small tickets.** A ticket has one purpose, can be tested on its own, and changes at most about 300 lines. A larger piece of work is split into several tickets before starting.
5. **Never diverge silently from the documents.** When the specification is unclear, contradictory, or seems wrong, Claude stops, explains the problem, and proposes a change of the documents (process of `ROADMAP.md` Section 5). Code is written only once the user has decided.
6. **Ask before adding a dependency.** Every new crate dependency is proposed in a plan, with its purpose and an alternative without it (`SECURITY.md` Section 6).
7. **One ticket, one session.** Each ticket is worked on in a fresh Claude Code session, which knows only the repository. At the end of a ticket, Claude gives two texts, each in its own code block:
   - **A commit message** in English, in the Conventional Commits style: a summary line of at most 72 characters (`feat(syntax): lex integer and float literals (T-0102)`), a blank line, then a short body saying what changed and why. The user makes the commit.
   - **The prompt for the next session**, in French, ready to paste. It names the next ticket of `TICKETS.md`, says what the finished ticket left in place that matters for it (new types, modules, decisions, document changes), lists the files and document sections to read, and ends by asking for a plan of action before any code. It never repeats this file: the next session reads `CLAUDE.md` first.

   A session that is asked to start a ticket reads `CLAUDE.md` and `TICKETS.md` before anything else, then follows the loop of rule 3.

## 2. Repository layout

```text
README.md, ROADMAP.md, SECURITY.md   overview, milestones, security model
TICKETS.md                           small tickets, maintained by Claude (Section 3)
CLAUDE.md                            this file
docs/                                normative documents (Section 4)
stdlib/                              declarations of the standard library: stdlib/<name>.ath is module std.<name>
conformance/                         conformance suite (docs/CONFORMANCE.md), milestones.toml, host_modules/chost.ath
crates/                              Rust workspace members (docs/EMBEDDING.md Section 1)
```

The crates are `athena-syntax`, `athena-compiler`, `athena-vm`, `athena-std`, `athena-derive`, `athena-cli`, and `athena-conformance`. The VM never depends on the compiler.

## 3. `TICKETS.md`

`TICKETS.md` breaks the milestones of `ROADMAP.md` into small tickets. Only the current milestone is detailed; later milestones keep one line each until they start.

```markdown
## Milestone 1 — Lexer and parser

### T-0102 — Lex integer and float literals
- **Status:** todo | planned | in progress | done
- **Depends on:** T-0101
- **Scope:** what the ticket does, in two or three sentences.
- **Done when:** the tests that must pass (unit tests, conformance folders or files).
- **Notes:** decisions taken during the ticket, links to document changes.
```

Ticket numbers are `T-MMNN`: `MM` is the milestone, `NN` the ticket within it. A ticket becomes `planned` when its plan is validated, `in progress` when its code is being given, and `done` when its checks pass.

## 4. Documents and what to read

The documents in `docs/` are the source of truth. Read the sections a ticket needs, not every document every time.

| Document | Read it for |
| :--- | :--- |
| `docs/SPEC.md` | Language semantics: types, bindings, access modes, errors, classes, async, host, tests |
| `docs/EBNF.md` | Lexer and parser |
| `docs/DIAGNOSTICS.md` | Error and warning codes, primary spans, JSON output |
| `docs/BYTECODE.md` | Bundle format, opcodes, fuel and memory costs, verifier, `.athasm` |
| `docs/STDLIB.md` and `stdlib/` | Standard library API and native costs |
| `docs/EMBEDDING.md` | Crates, Rust host API, scheduler, tickets, roots, hot reload |
| `docs/CONFORMANCE.md` | Test format, runner, conformance host |
| `docs/STYLE.md` | `athena fmt`, naming conventions for `.ath` files |
| `ROADMAP.md` | Milestones, their scope and exit criteria |
| `SECURITY.md` | Implementation requirements (Section 6) |

## 5. Rust rules

- **Edition and toolchain:** latest stable Rust, edition 2024, one Cargo workspace at the root with the crates under `crates/`.
- **Safety:** `#![forbid(unsafe_code)]` in every crate. No panic reachable from a source file, a bundle, or an API call: checked arithmetic and indexing, `Result` everywhere else. A panic in those paths is a bug.
- **Determinism:** no `HashMap` iteration order, system time, threads, randomness, or platform math in `athena-vm` and `athena-std` (use `libm`). Anything observable follows the documents exactly: fuel, memory estimates, hashing, float text form, sort.
- **No recursion on the Rust stack driven by script execution** in the VM; compiler recursion is bounded by the nesting limit (`SECURITY.md` Section 3.2).
- **Style:** `rustfmt` defaults, `clippy` with no warnings, doc comments on every public item, small modules with one purpose.
- **Errors:** compiler errors are `Diagnostic` values with the codes of `docs/DIAGNOSTICS.md`; VM failures are traps or `Result` values as specified in `docs/EMBEDDING.md`.

## 6. Checks before closing a ticket

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. From milestone 2 on: `cargo build --target wasm32-unknown-unknown -p athena-vm`
5. The conformance tests named in the ticket, with the runner (`athena-conformance --milestone N` once it exists).