//! Queries (Tasks glossary): what a Filter matches Tasks by, on their own Tags
//! and Due date.
//!
//! ```text
//! or   := and ('|' and)*
//! and  := not ('&' not)*
//! not  := '!' not | atom
//! atom := '*' | '@' tag | 'due' [op day] | '(' or ')'
//! op   := '<' | '<=' | '=' | '>=' | '>'
//! day  := 'today' | 'tomorrow' | YYYY-MM-DD
//! ```
//!
//! Whitespace between terms is ignored. A Tag matches exactly: `@work` does
//! not match `work/acme`. A Wildcard `*` in it stands for any characters or
//! none, `/` included: `@work*` does. A bare `*` matches every Task, Tagged
//! or not. A bare `due` matches Tasks with a Due date, so `!due` those
//! without; `due<=today` compares the calendar day the Due date falls on in
//! the client's zone with the day named, see `Now`. The atom rule is the one
//! place new terms would go.

use crate::due::{Day, Due, Now};
use penta_base::tag;
use std::cmp::Ordering;
use std::fmt;

/// Characters of a Query that aren't part of a Tag.
const SYNTAX: &str = "@&|!()<=> ";

/// The keyword of the Due date term; `@due` stays an ordinary Tag.
const DUE: &str = "due";

const WILDCARD: char = '*';

/// Parentheses nest no deeper than this, so that no text can exhaust the stack.
const MAX_DEPTH: usize = 64;

/// Why a text is no Query, and where: a position in characters, `text.len()`
/// being the end of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryError {
    pub position: usize,
    pub message: String,
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at {})", self.message, self.position)
    }
}

impl std::error::Error for QueryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expr {
    /// `*`: every Task.
    Any,
    Tag(String),
    /// `due`: the Task has a Due date.
    HasDue,
    /// `due<=today` and the like.
    DueOn(Comparison, Target),
    Not(Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

/// The operators of a Due date term, by how the Task's day compares to the
/// named one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Comparison {
    Before,
    OnOrBefore,
    On,
    OnOrAfter,
    After,
}

impl Comparison {
    fn holds(self, ordering: Ordering) -> bool {
        match self {
            Self::Before => ordering.is_lt(),
            Self::OnOrBefore => ordering.is_le(),
            Self::On => ordering.is_eq(),
            Self::OnOrAfter => ordering.is_ge(),
            Self::After => ordering.is_gt(),
        }
    }
}

/// The day a Due date term compares with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Today,
    Tomorrow,
    Day(Day),
}

impl Target {
    fn day(self, now: Now) -> Day {
        match self {
            Self::Today => now.today(),
            Self::Tomorrow => now.today().next(),
            Self::Day(day) => day,
        }
    }
}

/// A parsed Query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query(Expr);

impl Query {
    /// Reads `text`, or says what is wrong with it.
    pub fn parse(text: &str) -> Result<Self, QueryError> {
        let mut parser = Parser {
            chars: text.chars().collect(),
            at: 0,
        };
        let expr = parser.or(0)?;
        parser.skip_space();
        match parser.peek() {
            None => Ok(Self(expr)),
            Some(')') => Err(parser.error("Unexpected )")),
            Some(_) => Err(parser.error("Expected & or |")),
        }
    }

    /// The Tags the Query names, Wildcards included, that fit none of `known`:
    /// each once, in order of appearance.
    pub fn unmatched(&self, known: &[&str]) -> Vec<String> {
        let mut named = Vec::new();
        self.0.collect_tags(&mut named);
        named.retain(|t| !known.iter().any(|k| fits(t, k)));
        named
    }

    /// The Tags a Task needs to match, which a Task created in a Filter gets:
    /// the plain `@tag` terms, Wildcards excluded, when the Query is one `&`
    /// chain (parenthesized chains included), else none.
    pub fn required_tags(&self) -> Vec<String> {
        let mut required = Vec::new();
        self.0.collect_required(&mut required);
        required
    }

    /// Whether a Task carrying exactly `tags` and due `due` matches, `now`
    /// being the day it is.
    pub fn matches(&self, tags: &[String], due: Option<Due>, now: Now) -> bool {
        self.0.matches(tags, due, now)
    }
}

/// `text` as it may be typed: uppercase letters made lowercase, and everything
/// refused that is neither a Tag character nor an operator, parenthesis or
/// space. What is left may still not be a Query.
pub fn typed(text: &str) -> String {
    let mut kept = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        if SYNTAX.contains(c) || c == WILDCARD {
            kept.push(c);
        } else {
            kept.push_str(&tag::strip_forbidden(c.encode_utf8(&mut [0; 4])));
        }
    }
    kept
}

/// The Tag being typed at the end of `text`: what follows its last `@`, if
/// that `@` isn't followed by a space, operator or Wildcard. Empty right after
/// the `@`.
pub fn unfinished_tag(text: &str) -> Option<&str> {
    let word = text.rsplit_once('@')?.1;
    (!word.contains(|c: char| SYNTAX.contains(c) || c == WILDCARD)).then_some(word)
}

/// `text` with the Tag being typed at its end (see `unfinished_tag`) completed
/// to `tag`; `tag` is appended if there is none.
pub fn complete_tag(text: &str, tag: &str) -> String {
    let typed = unfinished_tag(text).map_or(0, str::len);
    format!("{}{tag}", &text[..text.len() - typed])
}

/// `text` with each term naming exactly `old` renamed to `new`. Wildcards,
/// longer names and everything else, spacing included, stay as typed.
pub fn rename_tag(text: &str, old: &str, new: &str) -> String {
    let mut renamed = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        let (before, term) = rest.split_at(at + 1);
        let end =
            (term.find(|c: char| c.is_whitespace() || SYNTAX.contains(c))).unwrap_or(term.len());
        renamed.push_str(before);
        renamed.push_str(if &term[..end] == old {
            new
        } else {
            &term[..end]
        });
        rest = &term[end..];
    }
    renamed + rest
}

/// Whether `tag` fits `named`, a Tag that may hold Wildcards.
fn fits(named: &str, tag: &str) -> bool {
    let mut parts = named.split(WILDCARD);
    let first = parts.next().unwrap_or_default();
    let Some(last) = parts.next_back() else {
        return named == tag;
    };
    let Some(mut rest) = tag.strip_prefix(first) else {
        return false;
    };
    // Taking each middle part at its first fit leaves the most for the rest.
    for part in parts {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.ends_with(last)
}

impl Expr {
    /// Adds each plain Tag of an `&` chain to `required`; nothing for an `|`.
    fn collect_required(&self, required: &mut Vec<String>) {
        match self {
            Self::Tag(tag) if !tag.contains(WILDCARD) && !required.contains(tag) => {
                required.push(tag.clone());
            }
            Self::And(parts) => parts.iter().for_each(|p| p.collect_required(required)),
            _ => {}
        }
    }

    fn collect_tags(&self, named: &mut Vec<String>) {
        match self {
            Self::Any | Self::HasDue | Self::DueOn(..) => {}
            Self::Tag(tag) => {
                if !named.contains(tag) {
                    named.push(tag.clone());
                }
            }
            Self::Not(inner) => inner.collect_tags(named),
            Self::And(parts) | Self::Or(parts) => {
                parts.iter().for_each(|p| p.collect_tags(named));
            }
        }
    }

    fn matches(&self, tags: &[String], due: Option<Due>, now: Now) -> bool {
        match self {
            Self::Any => true,
            Self::Tag(named) => tags.iter().any(|t| fits(named, t)),
            Self::HasDue => due.is_some(),
            Self::DueOn(comparison, target) => due.is_some_and(|d| {
                let day = d.day_in(now.offset_minutes);
                comparison.holds(day.cmp(&target.day(now)))
            }),
            Self::Not(inner) => !inner.matches(tags, due, now),
            Self::And(parts) => parts.iter().all(|p| p.matches(tags, due, now)),
            Self::Or(parts) => parts.iter().any(|p| p.matches(tags, due, now)),
        }
    }
}

struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn error(&self, message: &str) -> QueryError {
        self.error_at(self.at, message)
    }

    fn error_at(&self, position: usize, message: &str) -> QueryError {
        QueryError {
            position,
            message: message.to_owned(),
        }
    }

    /// `and ('|' and)*`; `depth` counts the open parentheses.
    fn or(&mut self, depth: usize) -> Result<Expr, QueryError> {
        self.list('|', depth, Self::and, Expr::Or)
    }

    fn and(&mut self, depth: usize) -> Result<Expr, QueryError> {
        self.list('&', depth, Self::not, Expr::And)
    }

    /// `item (sep item)*`, as one `item` if there is no `sep`.
    fn list(
        &mut self,
        sep: char,
        depth: usize,
        item: fn(&mut Self, usize) -> Result<Expr, QueryError>,
        join: fn(Vec<Expr>) -> Expr,
    ) -> Result<Expr, QueryError> {
        let mut parts = vec![item(self, depth)?];
        loop {
            self.skip_space();
            if self.peek() != Some(sep) {
                break;
            }
            self.at += 1;
            parts.push(item(self, depth)?);
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            join(parts)
        })
    }

    /// `'!'* atom`.
    fn not(&mut self, depth: usize) -> Result<Expr, QueryError> {
        let mut negations = 0;
        loop {
            self.skip_space();
            if self.peek() != Some('!') {
                break;
            }
            self.at += 1;
            negations += 1;
        }
        let expr = self.atom(depth)?;
        // Pairs cancel, so a long run of `!` builds no deep tree.
        Ok(if negations % 2 == 1 {
            Expr::Not(Box::new(expr))
        } else {
            expr
        })
    }

    fn atom(&mut self, depth: usize) -> Result<Expr, QueryError> {
        self.skip_space();
        match self.peek() {
            Some('*') => {
                self.at += 1;
                Ok(Expr::Any)
            }
            Some('@') => self.tag(),
            Some(c) if c.is_ascii_alphabetic() => self.due(),
            Some('(') => {
                let open = self.at;
                if depth == MAX_DEPTH {
                    return Err(self.error("Too many nested ("));
                }
                self.at += 1;
                let inner = self.or(depth + 1)?;
                self.skip_space();
                if self.peek() != Some(')') {
                    return Err(self.error_at(open, "Unclosed ("));
                }
                self.at += 1;
                Ok(inner)
            }
            _ => Err(self.error("Expected @tag, due, ! or (")),
        }
    }

    /// `due`, alone or with an operator and the day to compare with.
    fn due(&mut self) -> Result<Expr, QueryError> {
        let start = self.at;
        let word = self.word();
        if word != DUE {
            return Err(self.error_at(start, "Expected @tag, due, ! or ("));
        }
        self.skip_space();
        let Some(comparison) = self.comparison() else {
            return Ok(Expr::HasDue);
        };
        self.skip_space();
        let at = self.at;
        let target = match self.word().as_str() {
            "today" => Target::Today,
            "tomorrow" => Target::Tomorrow,
            text => match Due::parse(text) {
                Some(Due { date, time: None }) => Target::Day(date),
                _ => return Err(self.error_at(at, "Expected today, tomorrow or a date")),
            },
        };
        Ok(Expr::DueOn(comparison, target))
    }

    /// The operator at the cursor, if there is one.
    fn comparison(&mut self) -> Option<Comparison> {
        let first = self.peek()?;
        let (comparison, with_equals) = match first {
            '<' => (Comparison::Before, Comparison::OnOrBefore),
            '>' => (Comparison::After, Comparison::OnOrAfter),
            '=' => (Comparison::On, Comparison::On),
            _ => return None,
        };
        self.at += 1;
        if first != '=' && self.peek() == Some('=') {
            self.at += 1;
            return Some(with_equals);
        }
        Some(comparison)
    }

    /// Everything up to a space or an operator.
    fn word(&mut self) -> String {
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| !c.is_whitespace() && !SYNTAX.contains(c))
        {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    /// `@` and the Tag after it: everything up to a space or an operator. With
    /// each Wildcard taken for a letter, it must be a valid Tag, else no Tag
    /// could fit it.
    fn tag(&mut self) -> Result<Expr, QueryError> {
        let at = self.at;
        self.at += 1;
        let name = self.word();
        if name.is_empty() {
            return Err(self.error_at(at, "Expected a Tag after @"));
        }
        if !tag::is_valid(&name.replace(WILDCARD, "a")) {
            return Err(self.error_at(at, "Not a valid Tag"));
        }
        Ok(Expr::Tag(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::NOW;

    fn matches(query: &str, tags: &[&str]) -> bool {
        matches_due(query, tags, None, NOW)
    }

    fn matches_due(query: &str, tags: &[&str], due: Option<&str>, now: Now) -> bool {
        let tags: Vec<String> = tags.iter().map(|t| (*t).to_owned()).collect();
        let due = due.map(|d| Due::parse(d).unwrap());
        Query::parse(query).unwrap().matches(&tags, due, now)
    }

    /// The Queries that say which of the days around 2025-06-03 match.
    fn days_matching(query: &str) -> Vec<&'static str> {
        ["2025-06-02", "2025-06-03", "2025-06-04", "2025-06-05"]
            .into_iter()
            .filter(|d| matches_due(query, &[], Some(d), NOW))
            .collect()
    }

    #[test]
    fn completing_replaces_only_the_tag_being_typed() {
        assert_eq!(complete_tag("@a & !@w", "work"), "@a & !@work");
        assert_eq!(complete_tag("@work @", "home"), "@work @home");
    }

    #[test]
    fn renaming_a_tag_rewrites_exact_terms_only_and_keeps_the_rest_as_typed() {
        let text = " ( @wrok&!@wrok )|@wr*  | @wrok/x&@due<today @wroks";
        let renamed = rename_tag(text, "wrok", "work");
        assert_eq!(
            renamed,
            " ( @work&!@work )|@wr*  | @wrok/x&@due<today @wroks"
        );
        assert_eq!(
            Query::parse(&rename_tag("@wrok & !@x", "wrok", "work")),
            Query::parse("@work & !@x")
        );
        assert_eq!(rename_tag("@a@a", "a", "b"), "@b@b");
        assert_eq!(rename_tag("@a\t|@a", "a", "b"), "@b\t|@b");
        assert_eq!(rename_tag("*", "a", "b"), "*");
    }

    #[test]
    fn each_operator_compares_the_day_with_today_tomorrow_or_a_date() {
        let all = ["2025-06-02", "2025-06-03", "2025-06-04", "2025-06-05"];
        for (query, expected) in [
            ("due<today", &all[..1]),
            ("due<=today", &all[..2]),
            ("due=today", &all[1..2]),
            ("due>=today", &all[1..]),
            ("due>today", &all[2..]),
            ("due<tomorrow", &all[..2]),
            ("due<=tomorrow", &all[..3]),
            ("due=tomorrow", &all[2..3]),
            ("due>=tomorrow", &all[2..]),
            ("due>tomorrow", &all[3..]),
            ("due=2025-06-04", &all[2..3]),
            ("due<2025-06-04", &all[..2]),
            ("due>=2025-06-04", &all[2..]),
            ("due <= today", &all[..2]),
            ("due<=2025-06-03", &all[..2]),
        ] {
            assert_eq!(days_matching(query), expected, "{query}");
        }
    }

    #[test]
    fn a_task_without_a_due_date_matches_no_comparison_but_not_due() {
        for query in [
            "due<today",
            "due>today",
            "due=today",
            "due",
            "due<=2030-01-01",
        ] {
            assert!(!matches(query, &[]), "{query}");
        }
        assert!(matches("!due", &[]));
        assert!(!matches_due("!due", &[], Some("2025-06-03"), NOW));
        assert!(matches_due("due", &[], Some("2025-06-03"), NOW));
    }

    #[test]
    fn the_todoist_today_overview_combines_due_with_tags() {
        let query = "(due<=today | !due) & !@backlog";
        let at = |tags: &[&str], due| matches_due(query, tags, due, NOW);
        assert!(at(&[], None));
        assert!(at(&["work"], Some("2025-06-01")));
        assert!(at(&[], Some("2025-06-03")));
        assert!(!at(&[], Some("2025-06-04")));
        assert!(!at(&["backlog"], None));
        assert!(!at(&["backlog"], Some("2025-06-03")));
    }

    #[test]
    fn at_due_is_an_ordinary_tag() {
        assert!(matches("@due", &["due"]));
        assert!(!matches("@due", &["work"]));
        assert!(!matches_due("@due", &[], Some("2025-06-03"), NOW));
        assert!(matches("!@due", &[]));
        assert_eq!(Query::parse("@due & due").unwrap().required_tags(), ["due"]);
    }

    #[test]
    fn a_due_time_matches_by_the_day_it_falls_on_in_the_clients_zone() {
        // Due 17:00 in UTC matches `due<=today` from the morning (10:00).
        assert!(matches_due(
            "due<=today",
            &[],
            Some("2025-06-03T17:00Z"),
            NOW
        ));
        assert!(!matches_due(
            "due<today",
            &[],
            Some("2025-06-03T17:00Z"),
            NOW
        ));
        // Due 23:30 in Berlin (+02:00) is the next day in Tokyo (+09:00).
        let berlin = Some("2025-06-03T23:30+02:00");
        let at = |offset_minutes| Now {
            unix_seconds: 1_748_944_800,
            offset_minutes,
        };
        assert!(matches_due("due=today", &[], berlin, at(120)));
        assert!(!matches_due("due=today", &[], berlin, at(540)));
        assert!(matches_due("due=2025-06-04", &[], berlin, at(540)));
        // And today follows the zone: 2025-06-03T20:00Z is already June 4th in Tokyo.
        let late = Now {
            unix_seconds: 1_748_980_800,
            offset_minutes: 540,
        };
        assert_eq!(late.today().day, 4);
        assert!(matches_due("due=today", &[], Some("2025-06-04"), late));
    }

    #[test]
    fn a_bad_date_or_operand_is_an_error_where_it_starts() {
        for (text, position) in [
            ("due<=2025-99-01", 5),
            ("due<=soon", 5),
            ("due<=", 5),
            ("due<=2025-06-03T10:00Z", 5),
            ("due<=Today", 5),
            ("@a & due=2025-02-30", 9),
            ("duet", 0),
            ("due<>today", 4),
        ] {
            assert_eq!(Query::parse(text).unwrap_err().position, position, "{text}");
        }
    }

    fn error(text: &str) -> (usize, String) {
        let e = Query::parse(text).unwrap_err();
        (e.position, e.message)
    }

    #[test]
    fn a_query_lists_what_it_names_that_matches_no_known_tag_once() {
        let query = Query::parse("@work & !(@home | @nope | @nope) | @a/b | @*log | @*x*").unwrap();
        let known = ["work", "backlog"];
        assert_eq!(query.unmatched(&known), ["home", "nope", "a/b", "*x*"]);
    }

    #[test]
    fn a_wildcard_stands_for_any_characters_or_none() {
        assert!(matches("@*backlog", &["work-backlog"]));
        assert!(matches("@*backlog", &["backlog"]));
        assert!(!matches("@*backlog", &["backlog-old"]));
        assert!(matches("@*family*", &["my-family-trip"]));
        assert!(matches("@*family*", &["family"]));
        assert!(!matches("@*family*", &["fam"]));
        assert!(matches("@q*-2026", &["q3-2026"]));
        assert!(!matches("@q*-2026", &["q3-2025"]));
        assert!(matches("@a*b*a", &["aba"]));
        assert!(!matches("@a*b*a", &["ab"]));
        assert!(!matches("@ab*ba", &["aba"]));
        assert!(matches("@**x", &["x"]));
    }

    #[test]
    fn a_wildcard_crosses_slashes_but_a_plain_tag_stays_exact() {
        assert!(matches("@work*", &["work/acme"]));
        assert!(matches("@*acme", &["work/acme"]));
        assert!(matches("@*/acme", &["work/acme"]));
        assert!(!matches("@work", &["work/acme"]));
    }

    #[test]
    fn a_lone_wildcard_matches_any_tag() {
        assert!(matches("@*", &["a"]));
        assert!(!matches("@*", &[]));
        assert!(matches("!@*", &[]));
        assert!(matches("@* & !@b*", &["a"]));
    }

    #[test]
    fn a_bare_star_matches_every_task_and_combines() {
        assert!(matches("*", &[]));
        assert!(matches("*", &["a"]));
        assert!(matches("* & !@a", &["b"]));
        assert!(!matches("* & !@a", &["a"]));
        assert!(matches("@a | *", &[]));
        assert!(!matches("!*", &["a"]));
        assert!(Query::parse("*").unwrap().unmatched(&[]).is_empty());
    }

    fn required(query: &str) -> Vec<String> {
        Query::parse(query).unwrap().required_tags()
    }

    #[test]
    fn required_tags_are_the_plain_tags_of_an_and_chain() {
        assert_eq!(required("@work & !@review"), ["work"]);
        assert_eq!(required("@a & (@b & @a) & @c/d"), ["a", "b", "c/d"]);
        assert_eq!(required("@a"), ["a"]);
        assert_eq!(required("@a & (@b | @c)"), ["a"]);
        assert_eq!(required("@a & @b*"), ["a"]);
    }

    #[test]
    fn a_query_that_is_no_and_chain_requires_nothing() {
        for text in ["@a | @b", "@*x", "*", "!@a", "(@a | @b) | @c"] {
            assert!(required(text).is_empty(), "{text:?}");
        }
    }

    #[test]
    fn a_wildcard_that_could_never_fit_a_tag_is_an_error() {
        assert_eq!(error("@/*"), (0, "Not a valid Tag".into()));
        assert_eq!(error("@a*/"), (0, "Not a valid Tag".into()));
        assert_eq!(error("@*_a"), (0, "Not a valid Tag".into()));
    }

    #[test]
    fn typing_lowercases_and_refuses_what_a_tag_cannot_hold() {
        assert_eq!(
            typed("@Work & !(@Home_1 | @a/b-2)"),
            "@work & !(@home1 | @a/b-2)"
        );
        assert_eq!(typed("@a ä\n#"), "@a ");
        assert_eq!(typed("@*Family*"), "@*family*");
    }

    #[test]
    fn the_unfinished_tag_is_the_word_after_the_last_at() {
        assert_eq!(unfinished_tag("@wo"), Some("wo"));
        assert_eq!(unfinished_tag("@a & !@"), Some(""));
        assert_eq!(unfinished_tag("@a &"), None);
        assert_eq!(unfinished_tag("@a "), None);
        assert_eq!(unfinished_tag("(@a)"), None);
        assert_eq!(unfinished_tag(""), None);
    }

    #[test]
    fn a_wildcard_is_no_unfinished_tag() {
        assert_eq!(unfinished_tag("@*fam"), None);
        assert_eq!(unfinished_tag("@a* & @wo"), Some("wo"));
    }

    #[test]
    fn a_tag_matches_tasks_carrying_it() {
        assert!(matches("@work", &["home", "work"]));
        assert!(!matches("@work", &["home"]));
        assert!(!matches("@work", &[]));
    }

    #[test]
    fn a_tag_matches_exactly_not_its_nested_tags() {
        assert!(!matches("@work", &["work/acme"]));
        assert!(!matches("@work/acme", &["work"]));
        assert!(matches("@work/acme", &["work/acme"]));
    }

    #[test]
    fn not_and_or_combine_tags() {
        assert!(matches("@a & @b", &["a", "b"]));
        assert!(!matches("@a & @b", &["a"]));
        assert!(matches("@a | @b", &["b"]));
        assert!(!matches("@a | @b", &["c"]));
        assert!(matches("!@a", &["b"]));
        assert!(!matches("!@a", &["a"]));
        assert!(matches("@work & !@in-review", &["work"]));
        assert!(!matches("@work & !@in-review", &["work", "in-review"]));
    }

    #[test]
    fn not_binds_tighter_than_and_which_binds_tighter_than_or() {
        // @a | (@b & !@c)
        assert!(matches("@a | @b & !@c", &["a", "c"]));
        assert!(matches("@a | @b & !@c", &["b"]));
        assert!(!matches("@a | @b & !@c", &["b", "c"]));
        // (@a | @b) & !@c differs only by the parentheses
        assert!(!matches("(@a | @b) & !@c", &["a", "c"]));
        assert!(matches("(@a | @b) & !@c", &["a"]));
    }

    #[test]
    fn parentheses_group_and_negate() {
        assert!(matches("!(@a | @b)", &["c"]));
        assert!(!matches("!(@a | @b)", &["b"]));
        assert!(matches("((@a))", &["a"]));
        assert!(matches("!!@a", &["a"]));
        assert!(!matches("!!!@a", &["a"]));
    }

    #[test]
    fn whitespace_is_optional() {
        for text in ["@a&@b|!@c", " @a & @b | ! @c ", "@a\t&\n@b|!@c"] {
            assert!(matches(text, &["a", "b"]), "{text:?}");
            assert!(matches(text, &["x"]), "{text:?}");
            assert!(!matches(text, &["a", "c"]), "{text:?}");
        }
    }

    #[test]
    fn a_dangling_operator_is_an_error_where_a_term_was_expected() {
        assert_eq!(error("@a &"), (4, "Expected @tag, due, ! or (".into()));
        assert_eq!(error("| @a"), (0, "Expected @tag, due, ! or (".into()));
        assert_eq!(error("@a | | @b"), (5, "Expected @tag, due, ! or (".into()));
        assert_eq!(error("!"), (1, "Expected @tag, due, ! or (".into()));
        assert_eq!(error(""), (0, "Expected @tag, due, ! or (".into()));
    }

    #[test]
    fn an_unclosed_parenthesis_is_an_error_at_its_opening() {
        assert_eq!(error("(@a & @b"), (0, "Unclosed (".into()));
        assert_eq!(error("@a | (@b"), (5, "Unclosed (".into()));
    }

    #[test]
    fn a_stray_closing_parenthesis_or_missing_operator_is_an_error() {
        assert_eq!(error("@a)"), (2, "Unexpected )".into()));
        assert_eq!(error("@a @b"), (3, "Expected & or |".into()));
        assert_eq!(error("()"), (1, "Expected @tag, due, ! or (".into()));
    }

    #[test]
    fn an_invalid_tag_is_an_error_at_its_at_sign() {
        assert_eq!(error("@ a"), (0, "Expected a Tag after @".into()));
        assert_eq!(error("@a & @Work"), (5, "Not a valid Tag".into()));
        assert_eq!(error("@a_b"), (0, "Not a valid Tag".into()));
        assert_eq!(error("@/a"), (0, "Not a valid Tag".into()));
        assert_eq!(error("work"), (0, "Expected @tag, due, ! or (".into()));
    }

    #[test]
    fn positions_count_characters_not_bytes() {
        assert_eq!(error("@ä &"), (0, "Not a valid Tag".into()));
        assert_eq!(error("@a & ä"), (5, "Expected @tag, due, ! or (".into()));
    }

    #[test]
    fn absurd_nesting_is_refused_not_crashed_on() {
        let deep = format!("{}@a{}", "(".repeat(10_000), ")".repeat(10_000));
        assert_eq!(error(&deep).1, "Too many nested (");
        assert!(Query::parse(&format!("{}@a", "!".repeat(100_000))).is_ok());
    }
}
