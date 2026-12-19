//! Typed values of the test directives (`docs/CONFORMANCE.md` Section 4.1).

use std::error::Error;
use std::fmt;
use std::str::FromStr;

/// Version of `SPEC.md` that the suite covers (`docs/CONFORMANCE.md` Section 13).
pub const SUITE_VERSION: Version = Version::new(1, 10);

/// Version assumed for a test that has no `since` directive.
pub const DEFAULT_SINCE: Version = Version::new(1, 7);

/// Error returned when the text of a directive value is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueError {
    expected: &'static str,
    found: String,
}

impl ValueError {
    pub(crate) fn new(expected: &'static str, found: &str) -> Self {
        Self {
            expected,
            found: found.to_owned(),
        }
    }
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected {}, found `{}`", self.expected, self.found)
    }
}

impl Error for ValueError {}

/// Parses a decimal number written without a sign or a leading zero, in the
/// range of the integer type `T`.
pub(crate) fn parse_number<T: FromStr>(text: &str) -> Option<T> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if digits && !leading_zero {
        text.parse().ok()
    } else {
        None
    }
}

/// Parses the value of a directive that takes a 64-bit integer, such as `fuel`.
pub fn parse_integer(text: &str) -> Result<u64, ValueError> {
    parse_number(text).ok_or_else(|| ValueError::new("an unsigned 64-bit integer", text))
}

/// Parses the value of an `exit` directive.
pub fn parse_exit_code(text: &str) -> Result<u8, ValueError> {
    parse_number(text).ok_or_else(|| ValueError::new("an exit code from 0 to 255", text))
}

/// Parses a line number, as in `suspend-points`.
pub fn parse_line(text: &str) -> Result<u32, ValueError> {
    parse_number(text)
        .filter(|line| *line > 0)
        .ok_or_else(|| ValueError::new("a line number starting at 1", text))
}

/// Parses the value of a directive that is on or off, such as `release`.
pub fn parse_bool(text: &str) -> Result<bool, ValueError> {
    match text {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ValueError::new("`true` or `false`", text)),
    }
}

/// Kind of a test (`docs/CONFORMANCE.md` Section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestKind {
    /// Compiles, runs, and produces the expected output and exit code.
    RunPass,
    /// Compilation reports exactly the annotated errors.
    CompileFail,
    /// `athena check` succeeds; the program is not run.
    CheckPass,
    /// Compiles, runs, and stops with the expected trap.
    RunTrap,
    /// Compiles with exactly the annotated warnings, then runs.
    Warn,
    /// `athena test` reports only passing tests.
    TestPass,
    /// `athena test` reports the expected failing tests.
    TestFail,
    /// `athena fmt` produces the expected file.
    Fmt,
    /// Loading the bundle fails with the expected error.
    BytecodeReject,
}

impl TestKind {
    /// Every kind, in the order of `docs/CONFORMANCE.md` Section 3.
    pub const ALL: [Self; 9] = [
        Self::RunPass,
        Self::CompileFail,
        Self::CheckPass,
        Self::RunTrap,
        Self::Warn,
        Self::TestPass,
        Self::TestFail,
        Self::Fmt,
        Self::BytecodeReject,
    ];

    /// Name of the kind, as written in a `kind` directive.
    pub const fn name(self) -> &'static str {
        match self {
            Self::RunPass => "run-pass",
            Self::CompileFail => "compile-fail",
            Self::CheckPass => "check-pass",
            Self::RunTrap => "run-trap",
            Self::Warn => "warn",
            Self::TestPass => "test-pass",
            Self::TestFail => "test-fail",
            Self::Fmt => "fmt",
            Self::BytecodeReject => "bytecode-reject",
        }
    }
}

impl fmt::Display for TestKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for TestKind {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == text)
            .ok_or_else(|| ValueError::new("a test kind", text))
    }
}

/// Language version, compared number by number: `1.10` is later than `1.9`.
// The derived order relies on `major` being declared before `minor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// Major version number.
    pub major: u32,
    /// Minor version number.
    pub minor: u32,
}

impl Version {
    /// Creates the version `major.minor`.
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for Version {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.split_once('.')
            .and_then(|(major, minor)| Some(Self::new(parse_number(major)?, parse_number(minor)?)))
            .ok_or_else(|| ValueError::new("a version such as `1.10`", text))
    }
}

/// Kinds of `VmTrap`, in the order of `docs/SPEC.md` Section 15.
const TRAP_KINDS: [&str; 19] = [
    "IntegerOverflow",
    "DivisionByZero",
    "InvalidFloatToIntCast",
    "InvalidShift",
    "InvalidArgument",
    "IndexOutOfBounds",
    "MissingKey",
    "SliceInvalidated",
    "InvalidUtf8Boundary",
    "ConcurrentModification",
    "ExclusivityViolation",
    "StaleHandle",
    "MissingSymbol",
    "AssertionFailed",
    "Unreachable",
    "OutOfMemory",
    "StackOverflow",
    "FuelExhausted",
    "SuspendAcrossHostBoundary",
];

/// Name of a `VmTrap` kind listed in `docs/SPEC.md` Section 15.
///
/// The runner only compares names, so it does not depend on the VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrapKind(&'static str);

impl TrapKind {
    /// Name of the trap kind.
    pub const fn name(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for TrapKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl FromStr for TrapKind {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        TRAP_KINDS
            .into_iter()
            .find(|name| *name == text)
            .map(Self)
            .ok_or_else(|| ValueError::new("a trap kind of SPEC Section 15", text))
    }
}

/// Value of a `trap` directive: `Kind @ line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpectedTrap {
    /// Expected kind.
    pub kind: TrapKind,
    /// Line of the trapping instruction, starting at 1.
    pub line: u32,
}

impl fmt::Display for ExpectedTrap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} @ {}", self.kind, self.line)
    }
}

impl FromStr for ExpectedTrap {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (kind, line) = text
            .split_once('@')
            .ok_or_else(|| ValueError::new("a trap written `Kind @ line`", text))?;
        Ok(Self {
            kind: kind.trim().parse()?,
            line: parse_line(line.trim())?,
        })
    }
}

/// Load error code of a `reject` directive, from `E7000` to `E7999`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoadErrorCode(u32);

impl fmt::Display for LoadErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{}", self.0)
    }
}

impl FromStr for LoadErrorCode {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.strip_prefix('E')
            .and_then(parse_number)
            .filter(|code| (7000..=7999).contains(code))
            .map(Self)
            .ok_or_else(|| ValueError::new("a load error code `E7xxx`", text))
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
    fn integers_are_unsigned_and_decimal() {
        assert_eq!(parse_integer("0"), Ok(0));
        assert_eq!(parse_integer("18446744073709551615"), Ok(u64::MAX));
        for text in [
            "",
            "18446744073709551616",
            "-1",
            "+1",
            "007",
            "1_000",
            "0x10",
            "1.0",
            " 1",
            "1 ",
        ] {
            assert!(parse_integer(text).is_err(), "`{text}` should be rejected");
        }
    }

    #[test]
    fn exit_codes_fit_in_a_byte() {
        assert_eq!(parse_exit_code("0"), Ok(0));
        assert_eq!(parse_exit_code("255"), Ok(255));
        for text in ["", "256", "-1", "01", "2 "] {
            assert!(
                parse_exit_code(text).is_err(),
                "`{text}` should be rejected"
            );
        }
    }

    #[test]
    fn line_numbers_start_at_1() {
        assert_eq!(parse_line("1"), Ok(1));
        assert_eq!(parse_line("4294967295"), Ok(u32::MAX));
        for text in ["", "0", "-1", "01", "4294967296", " 1"] {
            assert!(parse_line(text).is_err(), "`{text}` should be rejected");
        }
    }

    #[test]
    fn booleans_are_true_or_false() {
        assert_eq!(parse_bool("true"), Ok(true));
        assert_eq!(parse_bool("false"), Ok(false));
        for text in ["", "True", "1", "yes", "true "] {
            assert!(parse_bool(text).is_err(), "`{text}` should be rejected");
        }
    }

    #[test]
    fn every_kind_is_parsed_from_its_name() {
        for kind in TestKind::ALL {
            assert_eq!(kind.name().parse(), Ok(kind));
        }
        assert_rejected::<TestKind>(&["", "run_pass", "Run-Pass", "parse-only", "warn "]);
    }

    #[test]
    fn versions_are_compared_number_by_number() {
        let parse = |text: &str| text.parse::<Version>().unwrap();
        assert!(parse("1.10") > parse("1.9"));
        assert!(parse("2.0") > parse("1.10"));
        assert_eq!(parse("1.10"), SUITE_VERSION);
        assert_eq!(parse("1.7"), DEFAULT_SINCE);
        assert_eq!(SUITE_VERSION.to_string(), "1.10");
    }

    #[test]
    fn malformed_versions_are_rejected() {
        assert_rejected::<Version>(&[
            "",
            "1",
            "1.",
            ".7",
            "v1.7",
            "1.07",
            "1.+7",
            "1.7.0",
            "1. 7",
            "1.4294967296",
        ]);
    }

    #[test]
    fn every_trap_kind_is_parsed_from_its_name() {
        for name in TRAP_KINDS {
            assert_eq!(name.parse::<TrapKind>().unwrap().name(), name);
        }
        assert_rejected::<TrapKind>(&["", "integerOverflow", "Overflow"]);
    }

    #[test]
    fn expected_trap_has_a_kind_and_a_line() {
        let trap: ExpectedTrap = "IntegerOverflow @ 9".parse().unwrap();
        assert_eq!(trap.kind.name(), "IntegerOverflow");
        assert_eq!(trap.line, 9);
        assert_eq!(trap.to_string(), "IntegerOverflow @ 9");
        assert_eq!("IntegerOverflow@9".parse(), Ok(trap));
        assert_rejected::<ExpectedTrap>(&[
            "IntegerOverflow",
            "IntegerOverflow @",
            "IntegerOverflow @ 0",
            "IntegerOverflow @ -1",
            "IntegerOverflow @ 9 @ 10",
            "Overflow @ 9",
            "@ 9",
        ]);
    }

    #[test]
    fn load_error_codes_are_in_the_e7_range() {
        let code: LoadErrorCode = "E7203".parse().unwrap();
        assert_eq!(code.to_string(), "E7203");
        assert_rejected::<LoadErrorCode>(&[
            "", "7203", "e7203", "E6999", "E8000", "E720", "E72030",
        ]);
    }

    #[test]
    fn errors_name_the_expected_form_and_the_value() {
        let error = "run_pass".parse::<TestKind>().unwrap_err();
        assert_eq!(error.to_string(), "expected a test kind, found `run_pass`");
    }
}
