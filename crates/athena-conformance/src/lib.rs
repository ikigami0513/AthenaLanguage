//! Conformance runner of the Athena language (`docs/CONFORMANCE.md`).
//!
//! The runner reads the tests of `conformance/`, invokes an implementation
//! only through its public commands, and reports the results. The
//! conformance host `chost` joins it at milestone 8.
#![forbid(unsafe_code)]
