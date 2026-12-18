//! Native parts of the Athena standard library and their registration in a
//! VM (`docs/STDLIB.md`). The declarations of each module are in `stdlib/`.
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
