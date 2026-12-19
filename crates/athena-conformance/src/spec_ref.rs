//! References of the `spec` directive (`docs/CONFORMANCE.md` Sections 12.1 and 12.3).

use std::fmt;
use std::str::FromStr;

use crate::value::{ValueError, parse_number};

/// Documents whose rules a test may cite.
const DOCUMENTS: [&str; 8] = [
    "SPEC",
    "STDLIB",
    "BYTECODE",
    "EBNF",
    "DIAGNOSTICS",
    "SECURITY",
    "STYLE",
    "CONFORMANCE",
];

/// What a test covers.
///
/// Only the form of a reference is checked here. Whether it exists, and
/// whether it names a rule or a whole section, is decided by `rules.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SpecRef {
    /// A rule or a section of a document, such as `SPEC 4.no-shadowing`.
    Document {
        /// Name of the document, without its extension.
        document: &'static str,
        /// Components of the identifier: `["4", "no-shadowing"]`. Never empty.
        path: Vec<String>,
    },
    /// A review decision, such as `B14`.
    Decision {
        /// Letter of the review.
        review: char,
        /// Number of the decision in the review, starting at 1.
        number: u32,
    },
}

impl fmt::Display for SpecRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document { document, path } => write!(f, "{document} {}", path.join(".")),
            Self::Decision { review, number } => write!(f, "{review}{number}"),
        }
    }
}

impl FromStr for SpecRef {
    type Err = ValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once(' ') {
            Some((document, path)) => parse_document_ref(document, path),
            None => parse_decision(text),
        }
        .ok_or_else(|| ValueError::new("a reference such as `SPEC 4.no-shadowing` or `B14`", text))
    }
}

fn parse_document_ref(document: &str, path: &str) -> Option<SpecRef> {
    let document = DOCUMENTS.into_iter().find(|name| *name == document)?;
    let path: Vec<&str> = path.split('.').collect();

    // A numbered section (`7.3`) takes at most one label; a section without a
    // number is made of words only (`std.json`, `conventions.failure-model`).
    let numbers = path
        .iter()
        .take_while(|part| parse_number::<u32>(part).is_some())
        .count();
    let words = &path[numbers..];
    if !words.iter().all(|word| is_word(word)) || (numbers > 0 && words.len() > 1) {
        return None;
    }
    Some(SpecRef::Document {
        document,
        path: path.into_iter().map(str::to_owned).collect(),
    })
}

fn parse_decision(text: &str) -> Option<SpecRef> {
    let review = text.chars().next().filter(char::is_ascii_uppercase)?;
    let number = parse_number(text.strip_prefix(review)?).filter(|number| *number > 0)?;
    Some(SpecRef::Decision { review, number })
}

/// Tells whether `text` is made of lowercase words separated by hyphens.
fn is_word(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_lowercase())
        && text.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_references_are_parsed_and_printed_back() {
        for text in [
            "SPEC 0",
            "SPEC 4.no-shadowing",
            "SPEC 0.f-strings",
            "STDLIB std.json",
            "STDLIB std.reflect.private",
            "STDLIB conventions.failure-model",
            "BYTECODE 7.8",
            "BYTECODE 7.3.overflow",
            "EBNF 2.3",
            "DIAGNOSTICS 15",
            "SECURITY 3.2",
            "STYLE 10",
            "CONFORMANCE 7.1",
            "A47",
            "B14",
            "E9",
        ] {
            let reference: SpecRef = text.parse().unwrap();
            assert_eq!(reference.to_string(), text);
        }
    }

    #[test]
    fn references_are_split_into_components() {
        assert_eq!(
            "SPEC 4.no-shadowing".parse(),
            Ok(SpecRef::Document {
                document: "SPEC",
                path: vec!["4".to_owned(), "no-shadowing".to_owned()],
            })
        );
        assert_eq!(
            "B14".parse(),
            Ok(SpecRef::Decision {
                review: 'B',
                number: 14,
            })
        );
    }

    #[test]
    fn malformed_references_are_rejected() {
        for text in [
            "",
            "SPEC",
            "SPEC ",
            "SPEC  4",
            "SPEC 4.",
            "SPEC .4",
            "SPEC 04",
            "SPEC 4.No_Shadowing",
            "SPEC 4.no--shadowing",
            "SPEC 4.no-shadowing-",
            "SPEC 4.label.other",
            "SPEC 4.label.2",
            "SPEC 15.hot-reload, C4",
            "spec 4",
            "EMBEDDING 5",
            "A",
            "A0",
            "A07",
            "a47",
            "AB1",
            "A47.x",
            "É1",
        ] {
            assert!(
                text.parse::<SpecRef>().is_err(),
                "`{text}` should be rejected"
            );
        }
    }
}
