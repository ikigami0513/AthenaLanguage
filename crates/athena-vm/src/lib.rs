//! Sandboxed, deterministic virtual machine of the Athena language.
//!
//! Holds the bundle loader and verifier, the interpreter, the heap and its
//! garbage collector, the scheduler, and the host API (`docs/BYTECODE.md`,
//! `docs/EMBEDDING.md`). It never depends on the compiler.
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
