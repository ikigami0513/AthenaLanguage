# Athena Security Model (`SECURITY.md`) — version 1.0

This document states what Athena protects, against whom, and how: the trust model, the guarantees of the compiler and the VM, the limits that bound every resource, the requirements on the implementation, the responsibilities of hosts, and the process for reporting vulnerabilities. It applies to `SPEC.md` v1.6, `BYTECODE.md` 1.0, and `EMBEDDING.md` 1.0.

## Contents

1. Trust Model
2. Guarantees
3. Resource Limits
4. Capabilities and Confinement
5. Toolchain and Packages
6. Implementation Requirements
7. Host Responsibilities
8. Deployment in Project Aegis
9. Reporting Vulnerabilities
10. Decisions

---

## 1. Trust Model

| Party | Trusted | Why |
| :--- | :--- | :--- |
| The **host** (Rust code embedding the VM, its registered modules and host functions) | Yes | It is the code that decides what scripts may do; its bugs are out of Athena's reach |
| The **toolchain** binaries (`athena`, the crates) | Yes | Built from the project's sources |
| **Script sources** | No | They may come from contributors, modders, or players; a script may be buggy or written to harm |
| **Bundles** (`.athc`) | No | A bundle can be modified after compilation, or forged by hand; the VM never assumes that a conforming compiler produced it |
| **Inputs** given to scripts (hook arguments, host responses carrying player data) | No | Scripts must validate them like any program; the VM's safety never depends on them |
| **Packages** (git dependencies) | No | Third-party source code, compiled with the same rules as the project's own code (Section 5) |

**Attacker model:** an attacker controls the sources and bundles given to a VM, and the data passed to scripts. The attacker does not control the host's Rust code or the machine it runs on.

---

## 2. Guarantees

Against that attacker, Athena guarantees:

1. **Memory safety of the host process.** No bundle, script, or input can cause undefined behavior, a crash, an out-of-bounds access, or a panic in the VM or the compiler. Every failure is a diagnostic, a load error, a trap, or a `Result` (`EMBEDDING.md` Section 14).
2. **Confinement.** A script can affect the world outside its VM only through the modules the host registered and the capabilities it granted (Section 4). There is no implicit access to files, the network, the clock, the environment, threads, or other VMs.
3. **Bounded resources.** Every resource a script can consume is bounded by a limit the host controls (Section 3). A script cannot hang the host, exhaust its memory, or overflow its stack.
4. **Isolation between VMs.** Two VMs share no mutable state; a trap, a memory exhaustion, or a reload in one VM has no effect on another.
5. **Determinism.** Given the same inputs, a VM behaves identically on every platform (SPEC Section 15). A script cannot observe the platform, the time (unless a time source is registered), memory addresses, GC timing, or hash values other than those defined by the seed.
6. **Integrity checks on bundles.** A bundle is verified completely before any of its code runs (`BYTECODE.md` Section 13). The content hash detects accidental corruption; it is **not** a signature and does not authenticate the bundle's origin (Section 7).

Athena does **not** guarantee:

- **Correctness of host functions.** A host function that writes files, trusts its arguments, or panics on `wasm32` breaks the guarantees above through its own code.
- **Secrecy against side channels.** Fuel consumption and suspension points are observable by the host, and by a script through the time source if fuel policy and time are linked by the host. Athena does not protect secrets held by scripts against a host or against other scripts of the same VM.
- **Protection of scripts from each other inside one VM.** All modules of a VM share one heap and one scheduler; module visibility is an engineering boundary, not a security boundary. Scripts that must not trust each other run in separate VMs.
- **Authenticity of bundles.** Hosts that load bundles from an untrusted channel sign them themselves (Section 7).

---

## 3. Resource Limits

### 3.1 Runtime

| Resource | Limit | Failure |
| :--- | :--- | :--- |
| CPU | Fuel budget of each `vm.call`, `vm.run_tasks`, and `vm.reload` | `FuelExhausted` trap or suspension (fuel policy) |
| Heap | `VmConfig::heap_limit` (estimated bytes, after a full collection) | `OutOfMemory` trap |
| Call depth | `VmConfig::max_frame_depth` per task | `StackOverflow` trap |
| Tasks | `VmConfig::max_tasks` | `OutOfMemory` trap on `spawn` |
| Host stack | Constant: script calls never recurse on the Rust stack; re-entrant host calls are bounded by `max_frame_depth` | — |
| Events | Each event is caused by a script action that costs fuel, so their number is bounded by the fuel given between two drains | — |
| Output | `print` text goes to the host's sink, which decides what to keep | — |

Every operation whose work grows with its input charges fuel proportionally (`BYTECODE.md` Section 8), so no single instruction can run unbounded work for a constant cost. Allocation sizes are charged before the allocation is made.

### 3.2 Compile Time

The compiler must stay bounded on hostile sources:

| Resource | Limit | Diagnostic |
| :--- | :--- | :--- |
| Nesting of blocks, expressions, types, and patterns | 256 levels | `E1018` |
| `comptime` evaluation | Closed list of expressions with no loops or calls (SPEC Section 4), so evaluation is linear in the source size; an integer overflow during folding is an error | `E3011` |
| Generic instantiation | Single body plus descriptors (SPEC Section 11): no code is generated per instantiation, so there is no instantiation explosion | — |
| Source size | No limit on file size; every phase is at most quasi-linear in the size of the sources, except type inference of a single expression, bounded by the nesting limit | — |

### 3.3 Loading

| Resource | Limit | Load error |
| :--- | :--- | :--- |
| Decoding | Every length read from the payload is checked against the bytes remaining before anything is allocated, so decoding allocates at most a constant factor of the bundle's size | `E7104` |
| Bundle structure | At most 2^16 modules, 2^24 functions per module, 2^16 locals per function, 2^24 instructions per function, `max_stack` at most 2^16 | `E7105` |
| Verification | Linear in the code size (one abstract interpretation pass per function, with join points merged) | — |

---

## 4. Capabilities and Confinement

- **Modules are capabilities.** A script can only import the modules the host declares to the compiler (`E2102`) and registers on the VM (`E7503`). In embedded mode no `std` module that touches the outside world (`std.fs`, `std.io`, `std.env`) is registered unless the host chooses to.
- **Reflection capabilities.** `std.reflect` and `std.reflect.private` are granted per VM (SPEC Section 14). Without `std.reflect.private`, no script can read or write private fields of another module; with it, module visibility no longer protects anything.
- **File system.** In standalone mode, `std.fs` confines every path to its root (the project directory or `--fs-root`), rejecting `..` and symbolic links that leave it (`STDLIB.md`, `std.fs`). Hosts that register `std.fs` in embedded mode configure a root the same way.
- **Time.** In embedded mode the default time source is a manual clock advanced by the host, so scripts observe only the time the host gives them.
- **Randomness.** There is no global random source; every generator is seeded explicitly (`std.random`).
- **Hash seed.** The seed is a VM input. A host exposed to hostile data used as `Dict` keys (player names, chat messages) draws a random seed per process and records it for replays, which protects against hash-flooding attacks.

---

## 5. Toolchain and Packages

- **Packages are source code only.** A package has no build script, no native code, and no installation hook. It is compiled with the project, under the same rules and the same allowed modules; a package cannot import a module the host does not offer.
- **Pinned versions.** `athena.lock` records the exact commit of every dependency, and its content hash; `athena build` refuses a dependency whose fetched content does not match (`E6103`).
- **No network at build time** other than `athena add` and fetching locked dependencies; `athena run`, `check`, `test`, and `build` with a complete lock work offline.
- **The compiler runs no script code.** `comptime` folding uses a closed list of expressions (Section 3.2); tests run only under `athena test`, in their own VMs, with the standalone capabilities and a manual clock.

---

## 6. Implementation Requirements

1. **No `unsafe` code** in `athena-syntax`, `athena-compiler`, `athena-vm`, and `athena-std` (`#![forbid(unsafe_code)]`). A future exception requires a written justification in this document and a dedicated fuzz target.
2. **No panic on any input.** Indexing, arithmetic, and decoding in the VM and the compiler use checked operations. A panic reached from a script, a bundle, or a source file is a security bug.
3. **No recursion on the Rust stack driven by script execution** (`BYTECODE.md` Section 5). Recursion in the compiler is bounded by the nesting limit of Section 3.2.
4. **Fuzzing,** run in continuous integration on every release candidate:
   - the lexer and parser, on arbitrary bytes;
   - the loader and verifier, on arbitrary bundles and on mutated valid bundles;
   - the VM, on bundles that pass the verifier, checking that no panic occurs and that native and `wasm32` builds give identical results (differential fuzzing);
   - `athena fmt`, checking idempotence and unchanged bytecode.
5. **Dependencies** of the core crates are kept few and audited (`cargo audit` and `cargo deny` in continuous integration).
6. **Defense in depth on types:** instructions check value tags at runtime unless the verifier proved them (`BYTECODE.md` Section 13, rule 6), so a verifier bug cannot become memory corruption.

---

## 7. Host Responsibilities

A host embedding Athena:

1. registers only the modules and capabilities its scripts need;
2. gives every call a fuel budget suited to its context (a player-triggered hook gets a small one) and sets `heap_limit`, `max_frame_depth`, and `max_tasks`;
3. validates every argument its host functions receive, as it would for any untrusted input, and never panics in them;
4. keeps host functions deterministic when sessions must be replayed;
5. treats script results as untrusted data: a script that returns a reward amount or a position is checked by the host's own rules;
6. draws a random hash seed per process when scripts handle hostile data, and records it;
7. **authenticates bundles** it loads from an untrusted channel (download, user upload) with its own signature or a trusted hash list; the bundle's content hash only detects corruption;
8. runs mutually distrustful scripts in separate VMs;
9. drains events and drops roots it no longer needs, so that its own memory use stays bounded.

---

## 8. Deployment in Project Aegis

Informative notes for the first host of Athena:

- **Server scripts are authoritative.** Quest logic, rewards, combat rules, and anything that changes the persistent world run on the server, in VMs whose bundles the server builds or verifies itself.
- **Client scripts are untrusted by the server.** Scripts running in the browser (`wasm32`) can be modified by a cheating player like any client code. They may predict, display, and animate, but every action they request is validated by the server.
- **Determinism helps validation.** Because a VM replays identically, the server can re-run a client script with the same inputs to check a claimed result, and record sessions to reproduce bugs.
- **Modding and player scripts**, if they are ever allowed, run in their own VMs with small budgets, no `std.reflect.private`, and only the host modules designed for them.

---

## 9. Reporting Vulnerabilities

- Vulnerabilities are reported **privately**, never in public issues. The contact address is published in the repository's `SECURITY.md` before the first public release.
- A report receives an answer within 7 days. A fix is prepared privately, released, and the vulnerability is then disclosed with credit to the reporter, unless they decline.
- Security fixes are made for the latest minor release of the current major version. A fix that requires changing a fuel cost or a runtime semantic follows the bundle format rules (`BYTECODE.md` Section 15) and is called out in the release notes.
- **In scope:** any violation of Section 2 through a source file, a bundle, a script input, or a sequence of API calls. **Out of scope:** bugs in host functions, attacks that require control of the host, and side channels listed in Section 2.

---

## 10. Decisions

1. Sources, bundles, script inputs, and packages are untrusted; the host and the toolchain are trusted.
2. One VM is one security domain: modules of the same VM are not protected from each other.
3. The bundle content hash is an integrity check, not an authentication; hosts sign bundles themselves.
4. Compile-time limits: nesting depth 256 (`E1018`), overflow in `comptime` folding (`E3011`).
5. Load-time limits on bundle structure (`E7105`), and decoding allocations bounded by the bundle's size.
6. No `unsafe` in the core crates, no panic on any input, and four fuzz targets in continuous integration.
7. Packages are source only, pinned by commit and content hash, with no build scripts.