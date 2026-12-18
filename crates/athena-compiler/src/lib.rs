//! Resolver, type checker, and code generator of the Athena language, with
//! the `.athasm` assembler and disassembler.
//!
//! The semantics are defined by `docs/SPEC.md`, the emitted bundles by
//! `docs/BYTECODE.md`, and the diagnostics by `docs/DIAGNOSTICS.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::arithmetic_side_effects
)]
