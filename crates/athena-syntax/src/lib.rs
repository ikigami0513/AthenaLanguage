//! Lexer, parser, syntax tree, and formatter of the Athena language.
//!
//! The grammar is defined by `docs/EBNF.md`; the diagnostics of the lexer
//! (`E0xxx`) and of the parser (`E1xxx`) by `docs/DIAGNOSTICS.md`.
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
