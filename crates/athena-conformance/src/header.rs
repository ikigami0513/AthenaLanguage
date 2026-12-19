//! Header of a single-file test (`docs/CONFORMANCE.md` Section 4.1).

use crate::raw::{DirectiveError, DirectiveErrorKind, DirectiveKey, RawDirective, Shape};

/// Start of a directive line.
const MARKER: &str = "//@";

/// Directives read from the header of a test, with every error found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawHeader {
    /// Well-formed directives, in the order of the file.
    pub directives: Vec<RawDirective>,
    /// Errors, in the order of the file.
    pub errors: Vec<DirectiveError>,
}

/// Reads the header of a single-file test.
///
/// A malformed or indented directive is an error but does not end the header,
/// so that one mistake does not make every following directive misplaced.
pub fn read_header(source: &str) -> RawHeader {
    let mut header = RawHeader::default();
    let mut in_header = true;
    for (line, text) in numbered_lines(source) {
        let result = if !is_directive(text) {
            in_header = false;
            continue;
        } else if in_header {
            parse_directive(line, text)
        } else {
            Err(DirectiveErrorKind::OutsideHeader)
        };
        match result {
            Ok(directive) => header.directives.push(directive),
            Err(kind) => header.errors.push(DirectiveError { line, kind }),
        }
    }
    header
}

/// Reports every directive line of a file that has no header, such as a
/// source file of a multi-module test.
pub fn stray_directives(source: &str) -> Vec<DirectiveError> {
    numbered_lines(source)
        .filter(|(_, text)| is_directive(text))
        .map(|(line, _)| DirectiveError {
            line,
            kind: DirectiveErrorKind::OutsideHeader,
        })
        .collect()
}

/// Lines of `source` without their terminator, numbered from 1. A byte order
/// mark at the start is ignored.
fn numbered_lines(source: &str) -> impl Iterator<Item = (u32, &str)> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    (1..).zip(source.lines())
}

/// Tells whether a line is a directive, even an indented or malformed one.
fn is_directive(text: &str) -> bool {
    text.trim_start_matches([' ', '\t']).starts_with(MARKER)
}

fn parse_directive(line: u32, text: &str) -> Result<RawDirective, DirectiveErrorKind> {
    let rest = text
        .strip_prefix(MARKER)
        .ok_or(DirectiveErrorKind::Indented)?;
    let (key, value) = split_directive(rest).ok_or(DirectiveErrorKind::Malformed)?;
    let key: DirectiveKey = key
        .parse()
        .map_err(|_| DirectiveErrorKind::Unknown(key.to_owned()))?;
    Ok(RawDirective {
        key,
        values: split_value(key.shape(), value),
        line,
    })
}

/// Splits what follows `//@` into the key and the value, without the space
/// that must come before each of them.
fn split_directive(rest: &str) -> Option<(&str, &str)> {
    let (key, value) = rest.strip_prefix(' ')?.split_once(':')?;
    if key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    let value = if value.is_empty() {
        value
    } else {
        value.strip_prefix(' ')?
    };
    Some((key, value))
}

fn split_value(shape: Shape, value: &str) -> Vec<String> {
    match shape {
        Shape::Single => vec![value.trim_matches(' ').to_owned()],
        Shape::Text => vec![value.to_owned()],
        Shape::CommaList => value
            .split(',')
            .map(|item| item.trim_matches(' ').to_owned())
            .collect(),
        Shape::Words => value
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys, values, and lines of a header that must have no error.
    fn read(source: &str) -> Vec<(&'static str, Vec<String>, u32)> {
        let header = read_header(source);
        assert_eq!(header.errors, [], "in {source:?}");
        header
            .directives
            .into_iter()
            .map(|directive| (directive.key.name(), directive.values, directive.line))
            .collect()
    }

    /// Values of a header made of one valid directive.
    fn values(source: &str) -> Vec<String> {
        let mut directives = read(source);
        assert_eq!(directives.len(), 1, "in {source:?}");
        directives.remove(0).1
    }

    /// Lines and kinds of the errors of a header.
    fn errors(source: &str) -> Vec<(u32, DirectiveErrorKind)> {
        read_header(source)
            .errors
            .into_iter()
            .map(|error| (error.line, error.kind))
            .collect()
    }

    #[test]
    fn a_header_ends_at_the_first_other_line() {
        let source = "//@ kind: run-pass\n//@ spec: A1\n// comment\n\ndef main():\n";
        let expected = [
            ("kind", vec!["run-pass".to_owned()], 1),
            ("spec", vec!["A1".to_owned()], 2),
        ];
        assert_eq!(read(source), expected);
    }

    #[test]
    fn every_directive_is_read() {
        for key in DirectiveKey::ALL {
            assert_eq!(values(&format!("//@ {key}: x")), ["x"]);
        }
    }

    #[test]
    fn values_are_split_by_shape() {
        assert_eq!(values("//@ ignore:  not, yet  "), ["not, yet"]);
        assert_eq!(
            values("//@ spec: SPEC 4 ,B14,  C6 "),
            ["SPEC 4", "B14", "C6"]
        );
        assert_eq!(values("//@ args:  a  b,c "), ["a", "b,c"]);
        assert_eq!(
            values("//@ trap: IndexOutOfBounds @ 3"),
            ["IndexOutOfBounds @ 3"]
        );
    }

    #[test]
    fn output_lines_are_kept_as_written() {
        assert_eq!(values("//@ stdout:   a: b, c  "), ["  a: b, c  "]);
        assert_eq!(values("//@ stderr: \ta\t"), ["\ta\t"]);
        let lines = read("//@ stdout: a\n//@ stdout:\n//@ stdout: a");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1], ("stdout", vec![String::new()], 2));
    }

    #[test]
    fn empty_values_are_kept() {
        for source in ["//@ stdout:", "//@ stdout: ", "//@ kind:", "//@ spec: "] {
            assert_eq!(values(source), [""], "in {source:?}");
        }
        assert_eq!(values("//@ spec: A1,,B2,"), ["A1", "", "B2", ""]);
        assert!(values("//@ args: ").is_empty());
    }

    #[test]
    fn malformed_directives_are_rejected() {
        for source in [
            "//@",
            "//@ ",
            "//@kind: warn",
            "//@  kind: warn",
            "//@\tkind: warn",
            "//@ kind",
            "//@ kind warn",
            "//@ kind : warn",
            "//@ kind:warn",
            "//@ kind:\twarn",
            "//@ : warn",
        ] {
            let expected = [(1, DirectiveErrorKind::Malformed)];
            assert_eq!(errors(source), expected, "in {source:?}");
        }
    }

    #[test]
    fn unknown_directives_are_rejected() {
        let unknown = |name: &str| [(1, DirectiveErrorKind::Unknown(name.to_owned()))];
        assert_eq!(errors("//@ stdou: 1"), unknown("stdou"));
        assert_eq!(errors("//@ Kind: warn"), unknown("Kind"));
        assert_eq!(errors("//@ command: run"), unknown("command"));
    }

    #[test]
    fn directives_after_the_header_are_rejected() {
        for source in [
            "//@ kind: warn\n\n//@ spec: A1",
            "//@ kind: warn\n// comment\n//@ spec: A1",
            "//@ kind: warn\ndef main():\n    //@ spec: A1",
            "//@ kind: warn\n/*\n\t//@ anything\n*/",
            "//@ kind: warn\nlet text = \"\"\"\n//@ spec: A1\n\"\"\"",
        ] {
            let expected = [(3, DirectiveErrorKind::OutsideHeader)];
            assert_eq!(errors(source), expected, "in {source:?}");
            assert_eq!(read_header(source).directives.len(), 1, "in {source:?}");
        }
        assert_eq!(
            errors("\n//@ kind: warn"),
            [(2, DirectiveErrorKind::OutsideHeader)]
        );
    }

    #[test]
    fn other_comments_are_not_directives() {
        let source = "//@ kind: warn\nlet a = 1 //@ spec: A1\n// //@ spec: A1\n///@ spec: A1\n";
        assert_eq!(read(source).len(), 1);
    }

    #[test]
    fn every_error_of_a_header_is_reported() {
        let source = "//@ kind: warn\n //@ spec: A1\n//@ stdou: 1\n//@exit: 1\n\
                      \t//@ exit: 1\n//@ exit: 2\n\n//@ args: a\n";
        let expected = [
            (2, DirectiveErrorKind::Indented),
            (3, DirectiveErrorKind::Unknown("stdou".to_owned())),
            (4, DirectiveErrorKind::Malformed),
            (5, DirectiveErrorKind::Indented),
            (8, DirectiveErrorKind::OutsideHeader),
        ];
        assert_eq!(errors(source), expected);
        let lines: Vec<u32> = read_header(source)
            .directives
            .iter()
            .map(|directive| directive.line)
            .collect();
        assert_eq!(lines, [1, 6]);
    }

    #[test]
    fn line_endings_and_byte_order_mark_are_ignored() {
        let unix = "//@ kind: run-pass\n//@ stdout: a \n//@ stdout:\n\ndef main():\n";
        let windows = unix.replace('\n', "\r\n");
        assert_eq!(read(&windows), read(unix));
        assert_eq!(read(&format!("\u{feff}{windows}")), read(unix));
    }

    #[test]
    fn a_file_may_have_no_header() {
        assert_eq!(read_header(""), RawHeader::default());
        assert_eq!(read_header("def main():\n"), RawHeader::default());
    }

    #[test]
    fn stray_directives_are_found_everywhere() {
        let source = "\u{feff}//@ kind: warn\r\ndef main():\r\n    //@\r\n    pass //@ a\r\n";
        let lines: Vec<u32> = stray_directives(source)
            .iter()
            .map(|error| error.line)
            .collect();
        assert_eq!(lines, [1, 3]);
    }
}
