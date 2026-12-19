//! Typed values of the directives that configure a run
//! (`docs/CONFORMANCE.md` Section 4.1).

use std::fmt;
use std::str::FromStr;

use crate::value::ValueError;

/// Declares an enum whose values are written as fixed names, so that the
/// variants and the names cannot diverge.
macro_rules! named_values {
    (
        $(#[$type_doc:meta])*
        $type:ident, $expected:literal;
        $($(#[$doc:meta])* $variant:ident = $name:literal,)*
    ) => {
        $(#[$type_doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $type {
            $($(#[$doc])* $variant,)*
        }

        impl $type {
            /// Every value, in the order of the documents.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Name of the value, as written in a directive.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }

        impl fmt::Display for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        impl FromStr for $type {
            type Err = ValueError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|value| value.name() == text)
                    .ok_or_else(|| ValueError::new($expected, text))
            }
        }
    };
}

named_values! {
    /// Behavior when the fuel runs out.
    FuelPolicy, "`trap` or `yield`";
    /// The program stops with `FuelExhausted`.
    Trap = "trap",
    /// The task is suspended until the next scheduler pass.
    Yield = "yield",
}

named_values! {
    /// Target that a test runs on.
    Target, "`native` or `wasm32`";
    /// The native target of the runner.
    Native = "native",
    /// The `wasm32` target.
    Wasm32 = "wasm32",
}

named_values! {
    /// Host that runs a test.
    TestHost, "`none` or `conformance`";
    /// No host: the test runs in standalone mode.
    None = "none",
    /// The conformance host (`docs/CONFORMANCE.md` Section 7).
    Conformance = "conformance",
}

named_values! {
    /// Warnings compared with the annotations.
    WarningCheck, "`all`";
    /// The reported warnings are exactly the annotated ones.
    All = "all",
}

named_values! {
    /// Capability that a host may grant (`docs/BYTECODE.md`, `required_capabilities`).
    Capability, "a capability, `std.reflect` or `std.reflect.private`";
    /// Reflection on public members.
    Reflect = "std.reflect",
    /// Reflection on private and protected members.
    ReflectPrivate = "std.reflect.private",
}

/// One value of a `capabilities` directive: `std.reflect` or `-std.reflect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapabilityChange {
    /// Capability that the value names.
    pub capability: Capability,
    /// Whether the capability is granted; a leading `-` removes it.
    pub granted: bool,
}

impl fmt::Display for CapabilityChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.granted { "" } else { "-" };
        write!(f, "{sign}{}", self.capability)
    }
}

impl FromStr for CapabilityChange {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (name, granted) = match text.strip_prefix('-') {
            Some(name) => (name, false),
            None => (text, true),
        };
        Ok(Self {
            capability: name.parse()?,
            granted,
        })
    }
}

/// Path of a module, such as `std.math`.
///
/// Only the form is checked: a path may contain a keyword or name a module
/// that does not exist.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModulePath(String);

impl ModulePath {
    /// The path, as written in an `import`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModulePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ModulePath {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.split('.').all(is_identifier) {
            Ok(Self(text.to_owned()))
        } else {
            Err(ValueError::new("a module path such as `std.math`", text))
        }
    }
}

/// Tells whether `text` has the form of an identifier (`docs/EBNF.md`
/// Section 1.3). Keywords are accepted.
fn is_identifier(text: &str) -> bool {
    let starts_well = text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
    let continues_well = text
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    starts_well && continues_well && text != "_"
}

/// Name of a file in the directory of the test.
///
/// Only the form is checked, not whether the file exists. Characters that
/// separate directories or drives on any platform are rejected, so that a
/// test means the same everywhere.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SiblingFile(String);

impl SiblingFile {
    /// The name of the file, without a directory.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SiblingFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SiblingFile {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let reserved = matches!(text, "" | "." | "..");
        let separator = text.contains(|c: char| matches!(c, '/' | '\\' | ':') || c.is_control());
        if reserved || separator || text.trim() != text {
            Err(ValueError::new("a file name without a directory", text))
        } else {
            Ok(Self(text.to_owned()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that each text is rejected when parsed as a `T`.
    fn assert_rejected<T: FromStr>(texts: &[&str]) {
        for text in texts {
            assert!(text.parse::<T>().is_err(), "`{text}` should be rejected");
        }
    }

    #[test]
    fn fuel_policies_are_parsed_from_their_names() {
        assert_eq!("trap".parse(), Ok(FuelPolicy::Trap));
        assert_eq!("yield".parse(), Ok(FuelPolicy::Yield));
        assert_rejected::<FuelPolicy>(&["", "Trap", "yield ", "stop"]);
    }

    #[test]
    fn a_target_is_a_single_name() {
        assert_eq!("native".parse(), Ok(Target::Native));
        assert_eq!("wasm32".parse(), Ok(Target::Wasm32));
        assert_rejected::<Target>(&["", "Native", " wasm32", "wasm", "native, wasm32"]);
    }

    #[test]
    fn hosts_are_parsed_from_their_names() {
        assert_eq!("none".parse(), Ok(TestHost::None));
        assert_eq!("conformance".parse(), Ok(TestHost::Conformance));
        assert_rejected::<TestHost>(&["", "None", "conformance ", "chost"]);
    }

    #[test]
    fn only_all_warnings_can_be_checked() {
        assert_eq!("all".parse(), Ok(WarningCheck::All));
        assert_rejected::<WarningCheck>(&["", "All", "all ", "true", "none"]);
    }

    #[test]
    fn capabilities_are_granted_or_removed() {
        for &capability in Capability::ALL {
            for granted in [true, false] {
                let change = CapabilityChange {
                    capability,
                    granted,
                };
                assert_eq!(change.to_string().parse(), Ok(change));
            }
        }
        let removed: CapabilityChange = "-std.reflect.private".parse().unwrap();
        assert_eq!(removed.capability, Capability::ReflectPrivate);
        assert!(!removed.granted);
        assert_rejected::<CapabilityChange>(&[
            "",
            "-",
            "- std.reflect",
            "--std.reflect",
            "+std.reflect",
            "std.reflect ",
            "std.Reflect",
            "std.io",
        ]);
    }

    #[test]
    fn module_paths_are_identifiers_separated_by_dots() {
        for text in ["chost", "std.math", "quests.herb_garden", "_a.B2"] {
            assert_eq!(text.parse::<ModulePath>().unwrap().as_str(), text);
        }
        assert_rejected::<ModulePath>(&[
            "",
            ".",
            "_",
            "std.",
            ".math",
            "std..math",
            "std. math",
            "std.math ",
            "std/math",
            "std.1a",
            "std.été",
        ]);
    }

    #[test]
    fn sibling_files_have_no_directory() {
        for text in ["expected.stdout", "fuel trace.txt", ".hidden"] {
            assert_eq!(text.parse::<SiblingFile>().unwrap().as_str(), text);
        }
        assert_rejected::<SiblingFile>(&[
            "", ".", "..", "../a", "dir/a", "/a", "a/", "dir\\a", "C:a", " a", "a ", "a\tb",
        ]);
    }

    #[test]
    fn errors_name_the_expected_values() {
        let error = "stop".parse::<FuelPolicy>().unwrap_err();
        assert_eq!(
            error.to_string(),
            "expected `trap` or `yield`, found `stop`"
        );
    }
}
