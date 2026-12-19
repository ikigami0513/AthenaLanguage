//! Raw form of the test directives (`docs/CONFORMANCE.md` Section 4.1).
//!
//! The header of a single-file test and `conformance.toml` both give a list
//! of [`RawDirective`]. Their values are split but not interpreted.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::value::ValueError;

/// How the value of a directive is written in a header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    /// One value; the spaces around it are ignored.
    Single,
    /// One line of text, kept exactly as written; the directive may be repeated.
    Text,
    /// Values separated by commas; the spaces around each one are ignored.
    CommaList,
    /// Words separated by one or more spaces.
    Words,
}

/// Declares [`DirectiveKey`] from one table, so that the variants, the names,
/// and the shapes cannot diverge.
macro_rules! directive_keys {
    ($($(#[$doc:meta])* $variant:ident = $name:literal, $shape:ident;)*) => {
        /// Key of a directive, in the order of `docs/CONFORMANCE.md` Section 4.1.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum DirectiveKey {
            $($(#[$doc])* $variant,)*
        }

        impl DirectiveKey {
            /// Every key, in the order of `docs/CONFORMANCE.md` Section 4.1.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Name of the key, as written in a test.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }

            /// How the value of the directive is written in a header.
            pub const fn shape(self) -> Shape {
                match self {
                    $(Self::$variant => Shape::$shape,)*
                }
            }
        }
    };
}

directive_keys! {
    /// Test kind.
    Kind = "kind", Single;
    /// References to what the test covers.
    Spec = "spec", CommaList;
    /// First version where the expectation holds.
    Since = "since", Single;
    /// Last version where the expectation holds.
    Until = "until", Single;
    /// One expected line of standard output.
    Stdout = "stdout", Text;
    /// Sibling file that holds the expected standard output.
    StdoutFile = "stdout-file", Single;
    /// One expected line of standard error.
    Stderr = "stderr", Text;
    /// Expected exit code.
    Exit = "exit", Single;
    /// Expected trap and its line.
    Trap = "trap", Single;
    /// Arguments passed to the program.
    Args = "args", Words;
    /// Hash seed of the run.
    HashSeed = "hash-seed", Single;
    /// Fuel budget of the run.
    FuelLimit = "fuel-limit", Single;
    /// Behavior when the fuel runs out.
    FuelPolicy = "fuel-policy", Single;
    /// Exact fuel consumed by the run.
    Fuel = "fuel", Single;
    /// Exact memory peak of the run.
    MemoryPeak = "memory-peak", Single;
    /// Sibling file that holds the expected fuel trace.
    FuelTrace = "fuel-trace", Single;
    /// Lines where running out of fuel suspended a task.
    SuspendPoints = "suspend-points", CommaList;
    /// Heap limit of the run.
    MemoryLimit = "memory-limit", Single;
    /// Whether the test is built with `--release`.
    Release = "release", Single;
    /// Modules registered by the host.
    Modules = "modules", CommaList;
    /// Capabilities granted or removed by the host.
    Capabilities = "capabilities", CommaList;
    /// Host that runs the test.
    Host = "host", Single;
    /// Sibling file that holds the scripted host responses.
    HostScript = "host-script", Single;
    /// Expected load error.
    Reject = "reject", Single;
    /// Whether the reported warnings are compared.
    CheckWarnings = "check-warnings", Single;
    /// Whether the bundle is disassembled and assembled again.
    Roundtrip = "roundtrip", Single;
    /// Whether the test uses names it does not declare.
    Fragment = "fragment", Single;
    /// Only target the test runs on.
    Targets = "targets", Single;
    /// Reason why the test is skipped.
    Ignore = "ignore", Single;
}

impl fmt::Display for DirectiveKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for DirectiveKey {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|key| key.name() == text)
            .ok_or_else(|| ValueError::new("the name of a directive", text))
    }
}

/// A directive whose values are not interpreted yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDirective {
    /// Key of the directive.
    pub key: DirectiveKey,
    /// Values, split according to the shape of the key. They may be empty:
    /// empty values are rejected when the directives are interpreted.
    pub values: Vec<String>,
    /// Line of the directive, starting at 1.
    pub line: u32,
}

/// An invalid directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveError {
    /// Line of the directive, starting at 1.
    pub line: u32,
    /// What is wrong.
    pub kind: DirectiveErrorKind,
}

/// What is wrong with a directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectiveErrorKind {
    /// The line is not of the form `//@ key: value`.
    Malformed,
    /// The line is in the header, but does not start with `//@`.
    Indented,
    /// The line is not in the header of a single-file test.
    OutsideHeader,
    /// No directive has this name.
    Unknown(String),
}

impl fmt::Display for DirectiveErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => f.write_str("malformed directive, expected `//@ key: value`"),
            Self::Indented => f.write_str("a directive cannot be indented"),
            Self::OutsideHeader => {
                f.write_str("a directive is allowed only in the header of a single-file test")
            }
            Self::Unknown(name) => write!(f, "unknown directive `{name}`"),
        }
    }
}

impl fmt::Display for DirectiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

impl Error for DirectiveError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_parsed_from_its_name() {
        assert_eq!(DirectiveKey::ALL.len(), 29);
        for key in DirectiveKey::ALL {
            assert_eq!(key.name().parse(), Ok(*key));
        }
        for text in ["", "Kind", "hash_seed", "kind ", "command"] {
            assert!(
                text.parse::<DirectiveKey>().is_err(),
                "`{text}` should be rejected"
            );
        }
    }

    #[test]
    fn only_lists_and_texts_have_a_special_shape() {
        let keys = |shape| -> Vec<&str> {
            DirectiveKey::ALL
                .iter()
                .filter(|key| key.shape() == shape)
                .map(|key| key.name())
                .collect()
        };
        assert_eq!(keys(Shape::Text), ["stdout", "stderr"]);
        assert_eq!(keys(Shape::Words), ["args"]);
        assert_eq!(
            keys(Shape::CommaList),
            ["spec", "suspend-points", "modules", "capabilities"]
        );
    }

    #[test]
    fn errors_give_the_line_and_the_reason() {
        let error = DirectiveError {
            line: 3,
            kind: DirectiveErrorKind::Unknown("stdou".to_owned()),
        };
        assert_eq!(error.to_string(), "line 3: unknown directive `stdou`");
    }
}
