//! Tokenizer: interface text to tokens, each with its line and column.

use crate::diagnostic::{Diagnostic, Pos};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A name or keyword; the parser decides which.
    Ident(String),
    /// The text of a `///` line, without the marker and one space.
    Doc(String),
    /// Punctuation: one of `SYMBOLS`.
    Symbol(&'static str),
    /// Once, last, so that the parser always has a token to point at.
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub pos: Pos,
}

/// Longest first, so that `->` and `::` are not read as their halves.
const SYMBOLS: [&str; 12] = ["->", "::", "{", "}", "(", ")", "[", "]", ",", ":", "=", "?"];

/// The tokens of `source`, ending in `Kind::End`. Characters that belong to no
/// token are reported to `errors` and skipped, so that one run finds them all.
pub fn tokenize(file: &str, source: &str, errors: &mut Vec<Diagnostic>) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut last = Pos { line: 1, column: 1 };
    for (index, text) in source.lines().enumerate() {
        let line = index as u32 + 1;
        let chars: Vec<char> = text.chars().collect();
        last = Pos {
            line,
            column: chars.len() as u32 + 1,
        };
        let mut at = 0;
        while at < chars.len() {
            let pos = Pos {
                line,
                column: at as u32 + 1,
            };
            let rest = &chars[at..];
            let c = chars[at];
            if c.is_whitespace() {
                at += 1;
            } else if rest.starts_with(&['/', '/']) {
                let doc = rest.starts_with(&['/', '/', '/']) && !rest.starts_with(&['/'; 4]);
                if doc {
                    let text: String = rest[3..].iter().collect();
                    let text = text.strip_prefix(' ').unwrap_or(&text).trim_end();
                    tokens.push(Token {
                        kind: Kind::Doc(text.to_owned()),
                        pos,
                    });
                }
                break;
            } else if c.is_ascii_alphabetic() || c == '_' {
                let length = rest
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || **c == '_')
                    .count();
                tokens.push(Token {
                    kind: Kind::Ident(rest[..length].iter().collect()),
                    pos,
                });
                at += length;
            } else if let Some(symbol) = SYMBOLS
                .iter()
                .find(|s| rest.len() >= s.len() && s.chars().zip(rest).all(|(a, b)| a == *b))
            {
                tokens.push(Token {
                    kind: Kind::Symbol(symbol),
                    pos,
                });
                at += symbol.len();
            } else {
                errors.push(Diagnostic::new(
                    file,
                    pos,
                    format!("unexpected character `{c}`"),
                ));
                at += 1;
            }
        }
    }
    tokens.push(Token {
        kind: Kind::End,
        pos: last,
    });
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<Kind> {
        let mut errors = Vec::new();
        let tokens = tokenize("t.bind", source, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        tokens.into_iter().map(|t| t.kind).collect()
    }

    fn ident(text: &str) -> Kind {
        Kind::Ident(text.to_owned())
    }

    #[test]
    fn names_and_symbols_are_told_apart() {
        assert_eq!(
            kinds("fn a_1() -> u32 = x::y"),
            vec![
                ident("fn"),
                ident("a_1"),
                Kind::Symbol("("),
                Kind::Symbol(")"),
                Kind::Symbol("->"),
                ident("u32"),
                Kind::Symbol("="),
                ident("x"),
                Kind::Symbol("::"),
                ident("y"),
                Kind::End,
            ]
        );
    }

    #[test]
    fn documentation_is_kept_and_other_comments_are_not() {
        assert_eq!(
            kinds("/// One.\n//// Not doc\n// Nor this\n///Two  \nfn"),
            vec![
                Kind::Doc("One.".into()),
                Kind::Doc("Two".into()),
                ident("fn"),
                Kind::End
            ]
        );
    }

    #[test]
    fn tokens_know_their_line_and_column() {
        let mut errors = Vec::new();
        let tokens = tokenize("t.bind", "a\n  é b", &mut errors);
        assert_eq!(
            errors[0].to_string(),
            "t.bind:2:3: unexpected character `é`"
        );
        assert_eq!(tokens[1].pos, Pos { line: 2, column: 5 });
    }

    #[test]
    fn every_stray_character_is_reported() {
        let mut errors = Vec::new();
        tokenize("t.bind", "a ; b #", &mut errors);
        assert_eq!(errors.len(), 2);
    }
}
