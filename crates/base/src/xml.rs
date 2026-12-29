//! A pull parser for XML, written out instead of pulled in as a crate
//! (ADR-0009). It reads what other parties send, WebDAV answers and EPUBs, so
//! any malformed input is an [`Error`], never a panic: nesting is bounded
//! ([`MAX_DEPTH`]) and no recursion is used. DTDs are skipped, internal subset
//! included: no entity declared in one is expanded and nothing external is ever
//! loaded, so `&name;` of such an entity reaches the caller as [`Event::Entity`].
//!
//! ```
//! # use penta_base::xml::{Event, Reader};
//! let mut text = String::new();
//! for event in Reader::new("<a>1 &amp; <![CDATA[2]]></a>") {
//!     match event.unwrap() {
//!         Event::Text(t) | Event::CData(t) => text.push_str(t),
//!         Event::Char(c) => text.push(c),
//!         _ => {}
//!     }
//! }
//! assert_eq!(text, "1 & 2");
//! ```

use std::borrow::Cow;
use std::fmt;

/// How deep elements may nest.
pub const MAX_DEPTH: usize = 256;

/// The longest reference, `&` and `;` left out, that is looked for.
const MAX_REFERENCE: usize = 32;

/// What is wrong with the input, and where (counted from 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub message: &'static str,
    pub line: usize,
    pub column: usize,
}

impl Error {
    fn at(src: &str, offset: usize, message: &'static str) -> Self {
        let before = &src[..offset.min(src.len())];
        let line = before.matches('\n').count() + 1;
        let start = before.rfind('\n').map_or(0, |n| n + 1);
        Self {
            message,
            line,
            column: before[start..].chars().count() + 1,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for Error {}

/// A name, such as `d:href`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Name<'a>(&'a str);

impl<'a> Name<'a> {
    /// The name as written, prefix included.
    pub fn qualified(&self) -> &'a str {
        self.0
    }

    /// The name without its namespace prefix: `href` for `d:href`.
    pub fn local(&self) -> &'a str {
        self.0.rsplit_once(':').map_or(self.0, |(_, local)| local)
    }
}

/// An attribute with its value unescaped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute<'a> {
    pub name: Name<'a>,
    pub value: Cow<'a, str>,
}

/// An element's name and attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element<'a> {
    pub name: Name<'a>,
    /// The text after the name, checked when the element was read.
    attributes: &'a str,
}

impl<'a> Element<'a> {
    /// The attributes in document order.
    pub fn attributes(&self) -> Attributes<'a> {
        Attributes {
            src: self.attributes,
            pos: 0,
        }
    }

    /// The value of the attribute whose local name is `local`.
    pub fn attribute(&self, local: &str) -> Option<Cow<'a, str>> {
        self.attributes()
            .find(|a| a.name.local() == local)
            .map(|a| a.value)
    }
}

/// What the parser meets, in document order. Text and references come apart:
/// `a &amp; b` is `Text("a ")`, `Char('&')`, `Text(" b")`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event<'a> {
    /// `<?xml version="1.0"?>`, its pseudo-attributes as attributes of an
    /// element named `xml`.
    Declaration(Element<'a>),
    Start(Element<'a>),
    End(Name<'a>),
    /// `<a/>`: there is no matching `End`.
    Empty(Element<'a>),
    Text(&'a str),
    CData(&'a str),
    /// A character reference or one of the five predefined entities, resolved.
    Char(char),
    /// Any other `&name;`. Never expanded; the caller decides what it means.
    Entity(&'a str),
    Comment(&'a str),
    ProcessingInstruction {
        target: &'a str,
        data: &'a str,
    },
}

/// The events of a document, one at a time. After an error or the end there
/// are none.
pub struct Reader<'a> {
    src: &'a str,
    pos: usize,
    open: Vec<Name<'a>>,
    done: bool,
}

impl<'a> Reader<'a> {
    pub fn new(src: &'a str) -> Self {
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        Self {
            src,
            pos: 0,
            open: Vec::new(),
            done: false,
        }
    }

    fn error<T>(&self, offset: usize, message: &'static str) -> Result<T, Error> {
        Err(Error::at(self.src, offset, message))
    }

    fn fail<T>(&self, (offset, message): Problem) -> Result<T, Error> {
        self.error(offset, message)
    }

    fn read(&mut self) -> Result<Option<Event<'a>>, Error> {
        loop {
            let rest = &self.src[self.pos..];
            let Some(&first) = rest.as_bytes().first() else {
                return match self.open.last() {
                    Some(_) => self.error(self.pos, "an element is never closed"),
                    None => Ok(None),
                };
            };
            match first {
                b'&' => return self.reference().map(Some),
                b'<' => {
                    if let Some(event) = self.markup()? {
                        return Ok(Some(event));
                    }
                }
                _ => {
                    let end = find_any(rest, 0, b"<&").unwrap_or(rest.len());
                    self.pos += end;
                    return Ok(Some(Event::Text(&rest[..end])));
                }
            }
        }
    }

    fn reference(&mut self) -> Result<Event<'a>, Error> {
        let at = self.pos;
        match reference(self.src, at) {
            Ok((resolved, end)) => {
                self.pos = end;
                Ok(match resolved {
                    Resolved::Char(c) => Event::Char(c),
                    Resolved::Entity(name) => Event::Entity(name),
                })
            }
            Err(problem) => self.fail(problem),
        }
    }

    /// The event of the markup at `pos`, none for what is skipped (a DTD).
    fn markup(&mut self) -> Result<Option<Event<'a>>, Error> {
        let at = self.pos;
        let rest = &self.src[at..];
        if let Some(body) = rest.strip_prefix("<!--") {
            let end = self.locate(body, "-->", at, "a comment is never closed")?;
            self.pos = at + 4 + end + 3;
            return Ok(Some(Event::Comment(&body[..end])));
        }
        if let Some(body) = rest.strip_prefix("<![CDATA[") {
            let end = self.locate(body, "]]>", at, "a CDATA section is never closed")?;
            self.pos = at + 9 + end + 3;
            return Ok(Some(Event::CData(&body[..end])));
        }
        if rest.starts_with("<!") {
            self.pos = skip_declaration(self.src, at).or_else(|p| self.fail(p))?;
            return Ok(None);
        }
        if let Some(body) = rest.strip_prefix("<?") {
            return self.instruction(at, body).map(Some);
        }
        if rest.starts_with("</") {
            return self.end_tag(at).map(Some);
        }
        self.start_tag(at).map(Some)
    }

    fn locate(
        &self,
        body: &str,
        needle: &str,
        at: usize,
        message: &'static str,
    ) -> Result<usize, Error> {
        body.find(needle)
            .map_or_else(|| self.error(at, message), Ok)
    }

    fn instruction(&mut self, at: usize, body: &'a str) -> Result<Event<'a>, Error> {
        let end = self.locate(body, "?>", at, "a processing instruction is never closed")?;
        let inner = &body[..end];
        let target_len = inner.bytes().position(is_space).unwrap_or(inner.len());
        let target = &inner[..target_len];
        let base = at + 2;
        if let Err(problem) = check_name(self.src, base, target_len) {
            return self.fail(problem);
        }
        self.pos = base + end + 2;
        let data = inner[target_len..].trim_matches(|c| is_space(c as u8));
        if target != "xml" || at != 0 {
            return Ok(Event::ProcessingInstruction { target, data });
        }
        let element = Element {
            name: Name(target),
            attributes: &inner[target_len..],
        };
        for attribute in checked_attributes(inner, target_len, base) {
            if let Err(problem) = attribute {
                return self.fail(problem);
            }
        }
        Ok(Event::Declaration(element))
    }

    fn end_tag(&mut self, at: usize) -> Result<Event<'a>, Error> {
        let start = at + 2;
        let rest = &self.src[start..];
        let Some(close) = rest.find('>') else {
            return self.error(at, "a closing tag is never finished");
        };
        let name = &rest[..close].trim_end_matches(|c| is_space(c as u8));
        if let Err(problem) = check_name(self.src, start, name.len()) {
            return self.fail(problem);
        }
        let Some(open) = self.open.pop() else {
            return self.error(at, "a closing tag has no opening tag");
        };
        if open.0 != *name {
            return self.error(at, "a closing tag does not match the open element");
        }
        self.pos = start + close + 1;
        Ok(Event::End(open))
    }

    fn start_tag(&mut self, at: usize) -> Result<Event<'a>, Error> {
        let name_start = at + 1;
        let name_len = name_length(self.src, name_start);
        if let Err(problem) = check_name(self.src, name_start, name_len) {
            return self.fail(problem);
        }
        let name = Name(&self.src[name_start..name_start + name_len]);
        let attributes_start = name_start + name_len;
        let mut pos = attributes_start;
        let (empty, end) = loop {
            match next_attribute(self.src, pos) {
                Ok(Step::Attribute(_, next)) => pos = next,
                Ok(Step::Close { empty, end }) => break (empty, end),
                Ok(Step::Eof) => return self.error(at, "a tag is never finished"),
                Err(problem) => return self.fail(problem),
            }
        };
        let element = Element {
            name,
            attributes: &self.src[attributes_start..end - if empty { 2 } else { 1 }],
        };
        self.pos = end;
        if empty {
            return Ok(Event::Empty(element));
        }
        if self.open.len() >= MAX_DEPTH {
            return self.error(at, "elements are nested too deeply");
        }
        self.open.push(name);
        Ok(Event::Start(element))
    }
}

impl<'a> Iterator for Reader<'a> {
    type Item = Result<Event<'a>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let event = self.read().transpose();
        self.done = !matches!(event, Some(Ok(_)));
        event
    }
}

/// The attributes of an [`Element`].
pub struct Attributes<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Iterator for Attributes<'a> {
    type Item = Attribute<'a>;

    fn next(&mut self) -> Option<Attribute<'a>> {
        // The reader checked the text; it ends here on anything else.
        match next_attribute(self.src, self.pos) {
            Ok(Step::Attribute(attribute, next)) => {
                self.pos = next;
                Some(attribute)
            }
            _ => None,
        }
    }
}

/// An offset and what is wrong there.
type Problem = (usize, &'static str);

enum Step<'a> {
    Attribute(Attribute<'a>, usize),
    /// `>` or `/>` was met; `end` is after it.
    Close {
        empty: bool,
        end: usize,
    },
    Eof,
}

enum Resolved<'a> {
    Char(char),
    Entity(&'a str),
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

fn find_any(s: &str, from: usize, needles: &[u8]) -> Option<usize> {
    s.as_bytes()[from..]
        .iter()
        .position(|b| needles.contains(b))
        .map(|n| n + from)
}

/// Where the name at `at` ends.
fn name_length(src: &str, at: usize) -> usize {
    src.as_bytes()[at..]
        .iter()
        .position(|&b| is_space(b) || b"/>=<\"'&?".contains(&b))
        .unwrap_or(src.len() - at)
}

fn check_name(src: &str, at: usize, len: usize) -> Result<(), Problem> {
    let name = &src[at..at + len];
    match name.bytes().next() {
        None => Err((at, "a name is missing")),
        Some(b'0'..=b'9' | b'-' | b'.') => Err((at, "a name starts with an invalid character")),
        _ => Ok(()),
    }
}

/// The attribute or the end of the tag after `pos`, skipping white space.
fn next_attribute(src: &str, mut pos: usize) -> Result<Step<'_>, Problem> {
    let bytes = src.as_bytes();
    let skip = |mut at: usize| {
        while bytes.get(at).is_some_and(|&b| is_space(b)) {
            at += 1;
        }
        at
    };
    let spaced = skip(pos);
    match bytes.get(spaced) {
        None => return Ok(Step::Eof),
        Some(b'>') => {
            return Ok(Step::Close {
                empty: false,
                end: spaced + 1,
            });
        }
        Some(b'/') if bytes.get(spaced + 1) == Some(&b'>') => {
            return Ok(Step::Close {
                empty: true,
                end: spaced + 2,
            });
        }
        Some(b'/') => return Err((spaced, "'/' must be followed by '>'")),
        Some(_) => {}
    }
    pos = spaced;
    let name_len = name_length(src, pos);
    if name_len == 0 {
        return Err((pos, "an attribute name is missing"));
    }
    check_name(src, pos, name_len)?;
    let name = Name(&src[pos..pos + name_len]);
    let eq = skip(pos + name_len);
    if bytes.get(eq) != Some(&b'=') {
        return Err((eq, "an attribute needs '=' and a value"));
    }
    let quote_at = skip(eq + 1);
    let Some(&quote @ (b'"' | b'\'')) = bytes.get(quote_at) else {
        return Err((quote_at, "an attribute value needs quotes"));
    };
    let value_start = quote_at + 1;
    let Some(len) = bytes[value_start..].iter().position(|&b| b == quote) else {
        return Err((quote_at, "an attribute value is never closed"));
    };
    let raw = &src[value_start..value_start + len];
    if raw.contains('<') {
        return Err((value_start, "'<' must be escaped in an attribute value"));
    }
    let value = unescape(raw).map_err(|(at, m)| (value_start + at, m))?;
    let end = value_start + len + 1;
    if bytes
        .get(end)
        .is_some_and(|&b| !is_space(b) && b != b'>' && b != b'/')
    {
        return Err((end, "attributes must be separated by white space"));
    }
    Ok(Step::Attribute(Attribute { name, value }, end))
}

/// Declaration pseudo-attributes of `inner[from..]`, at `base` in the source.
fn checked_attributes(
    inner: &str,
    from: usize,
    base: usize,
) -> impl Iterator<Item = Result<(), Problem>> {
    let mut pos = from;
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        match next_attribute(inner, pos) {
            Ok(Step::Attribute(_, next)) => {
                pos = next;
                Some(Ok(()))
            }
            Ok(_) => {
                done = true;
                None
            }
            Err((at, message)) => {
                done = true;
                Some(Err((base + at, message)))
            }
        }
    })
}

/// The text of `raw` with references resolved; unknown entities are dropped.
fn unescape(raw: &str) -> Result<Cow<'_, str>, Problem> {
    let Some(first) = raw.find('&') else {
        return Ok(Cow::Borrowed(raw));
    };
    let mut out = String::with_capacity(raw.len());
    out.push_str(&raw[..first]);
    let mut pos = first;
    while pos < raw.len() {
        match find_any(raw, pos, b"&") {
            Some(amp) => {
                out.push_str(&raw[pos..amp]);
                let (resolved, end) = reference(raw, amp)?;
                if let Resolved::Char(c) = resolved {
                    out.push(c);
                }
                pos = end;
            }
            None => {
                out.push_str(&raw[pos..]);
                break;
            }
        }
    }
    Ok(Cow::Owned(out))
}

/// The reference at `at` (an `&`) and the offset after it.
fn reference(src: &str, at: usize) -> Result<(Resolved<'_>, usize), Problem> {
    let body = &src.as_bytes()[at + 1..];
    let Some(len) = body.iter().take(MAX_REFERENCE + 1).position(|&b| b == b';') else {
        return Err((at, "'&' starts no reference; write '&amp;'"));
    };
    let name = &src[at + 1..at + 1 + len];
    let end = at + len + 2;
    if name.is_empty() {
        return Err((at, "a reference has no name"));
    }
    if let Some(number) = name.strip_prefix('#') {
        let (digits, radix) = match number.strip_prefix('x') {
            Some(hex) => (hex, 16),
            None => (number, 10),
        };
        let valid = !digits.is_empty() && digits.chars().all(|c| c.is_digit(radix));
        let c = u32::from_str_radix(digits, radix)
            .ok()
            .filter(|_| valid)
            .and_then(char::from_u32)
            .filter(|&c| c != '\0');
        return c
            .map(|c| (Resolved::Char(c), end))
            .ok_or((at, "a character reference is not a character"));
    }
    if name.bytes().any(|b| is_space(b) || b"<&\"'".contains(&b)) {
        return Err((at, "'&' starts no reference; write '&amp;'"));
    }
    let predefined = match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => None,
    };
    Ok((
        predefined.map_or(Resolved::Entity(name), Resolved::Char),
        end,
    ))
}

/// The offset after the `<!...>` declaration at `at`, a DTD or otherwise. An
/// internal subset in `[...]` may hold quotes, comments and instructions
/// that hide a `]` or `>`.
fn skip_declaration(src: &str, at: usize) -> Result<usize, Problem> {
    let bytes = src.as_bytes();
    let mut pos = at + 2;
    let mut in_subset = false;
    while let Some(&b) = bytes.get(pos) {
        match b {
            b'"' | b'\'' => {
                let Some(len) = bytes[pos + 1..].iter().position(|&q| q == b) else {
                    return Err((pos, "a quote in a declaration is never closed"));
                };
                pos += len + 2;
            }
            b'<' if in_subset && src[pos..].starts_with("<!--") => {
                let Some(len) = src[pos + 4..].find("-->") else {
                    return Err((pos, "a comment is never closed"));
                };
                pos += len + 7;
            }
            b'<' if in_subset && src[pos..].starts_with("<?") => {
                let Some(len) = src[pos + 2..].find("?>") else {
                    return Err((pos, "a processing instruction is never closed"));
                };
                pos += len + 4;
            }
            b'[' => {
                in_subset = true;
                pos += 1;
            }
            b']' => {
                in_subset = false;
                pos += 1;
            }
            b'>' if !in_subset => return Ok(pos + 1),
            _ => pos += 1,
        }
    }
    Err((at, "a declaration is never closed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The events as short strings, or the error.
    fn events(src: &str) -> Result<Vec<String>, Error> {
        Reader::new(src)
            .map(|e| {
                e.map(|e| match e {
                    Event::Declaration(x) => format!("?xml {}", attrs(&x)),
                    Event::Start(x) => format!("<{} {}", x.name.qualified(), attrs(&x))
                        .trim_end()
                        .to_owned(),
                    Event::End(n) => format!("</{}", n.qualified()),
                    Event::Empty(x) => format!("<{}/ {}", x.name.qualified(), attrs(&x))
                        .trim_end()
                        .to_owned(),
                    Event::Text(t) => format!("text {t:?}"),
                    Event::CData(t) => format!("cdata {t:?}"),
                    Event::Char(c) => format!("char {c:?}"),
                    Event::Entity(n) => format!("entity {n}"),
                    Event::Comment(c) => format!("comment {c:?}"),
                    Event::ProcessingInstruction { target, data } => {
                        format!("pi {target} {data:?}")
                    }
                })
            })
            .collect()
    }

    fn attrs(element: &Element) -> String {
        element
            .attributes()
            .map(|a| format!("{}={:?}", a.name.qualified(), a.value))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn error(src: &str) -> String {
        events(src).unwrap_err().to_string()
    }

    #[test]
    fn every_kind_of_event_is_yielded_in_order() {
        let src = "<?xml version=\"1.0\" encoding='utf-8'?>\n<!-- c --><?app go now ?>\
                   <a x=\"1\" y = '2'><b/>t&amp;&#65;&#x42;&e;<![CDATA[<raw>]]></a>";
        assert_eq!(
            events(src).unwrap(),
            [
                "?xml version=\"1.0\" encoding=\"utf-8\"",
                "text \"\\n\"",
                "comment \" c \"",
                "pi app \"go now\"",
                "<a x=\"1\" y=\"2\"",
                "<b/",
                "text \"t\"",
                "char '&'",
                "char 'A'",
                "char 'B'",
                "entity e",
                "cdata \"<raw>\"",
                "</a",
            ]
        );
    }

    #[test]
    fn names_have_a_local_part_and_attributes_are_unescaped() {
        let mut reader = Reader::new(r#"<d:a xmlns:d="DAV:" t="a&lt;b&#33;&x;"/>"#);
        let Some(Ok(Event::Empty(element))) = reader.next() else {
            panic!("no empty element");
        };
        assert_eq!(element.name.local(), "a");
        assert_eq!(element.name.qualified(), "d:a");
        assert_eq!(element.attribute("t").unwrap(), "a<b!");
        assert_eq!(element.attribute("d").unwrap(), "DAV:");
        assert_eq!(element.attribute("nope"), None);
        assert!(reader.next().is_none());
    }

    #[test]
    fn text_borrows_from_the_input() {
        let src = String::from("<a>word</a>");
        let Some(Ok(Event::Text(text))) = Reader::new(&src).nth(1) else {
            panic!("no text");
        };
        assert!(std::ptr::eq(text.as_ptr(), src[3..].as_ptr()));
    }

    #[test]
    fn a_byte_order_mark_is_skipped() {
        assert_eq!(
            events("\u{feff}<?xml version='1.0'?><a/>").unwrap().len(),
            2
        );
    }

    #[test]
    fn a_dtd_is_skipped_and_its_entities_stay_unexpanded() {
        let src = "<?xml version=\"1.0\"?><!DOCTYPE lolz [\n\
                   <!ENTITY lol \"lol\"><!ENTITY lol2 \"&lol;&lol;\">\n\
                   <!ENTITY x SYSTEM \"file:///etc/passwd\">\n\
                   <!-- ] > --><?pi ] > ?><!ENTITY q \"]>\">\n]>\n<a>&lol2;&x;</a>";
        assert_eq!(
            events(src).unwrap()[1..],
            ["text \"\\n\"", "<a", "entity lol2", "entity x", "</a"]
        );
        assert_eq!(
            events("<!DOCTYPE a PUBLIC \"-//x>\" \"http://x/a.dtd\"><a/>").unwrap(),
            ["<a/"]
        );
    }

    #[test]
    fn errors_say_what_and_where() {
        for (src, message) in [
            (
                "<a>\n  <b></a>",
                "line 2, column 6: a closing tag does not match the open element",
            ),
            (
                "<a></a></a>",
                "line 1, column 8: a closing tag has no opening tag",
            ),
            ("<a>", "line 1, column 4: an element is never closed"),
            (
                "<a x=1/>",
                "line 1, column 6: an attribute value needs quotes",
            ),
            (
                "<a x=\"1/>",
                "line 1, column 6: an attribute value is never closed",
            ),
            (
                "<a x=\"1\"y=\"2\"/>",
                "line 1, column 9: attributes must be separated by white space",
            ),
            (
                "<a x/>",
                "line 1, column 5: an attribute needs '=' and a value",
            ),
            (
                "<a x=\"<\"/>",
                "line 1, column 7: '<' must be escaped in an attribute value",
            ),
            ("<a/ >", "line 1, column 3: '/' must be followed by '>'"),
            ("<a", "line 1, column 1: a tag is never finished"),
            ("<>", "line 1, column 2: a name is missing"),
            (
                "<1/>",
                "line 1, column 2: a name starts with an invalid character",
            ),
            (
                "<a>a & b</a>",
                "line 1, column 6: '&' starts no reference; write '&amp;'",
            ),
            (
                "<a>&#0;</a>",
                "line 1, column 4: a character reference is not a character",
            ),
            (
                "<a>&#xD800;</a>",
                "line 1, column 4: a character reference is not a character",
            ),
            (
                "<a>&#+1;</a>",
                "line 1, column 4: a character reference is not a character",
            ),
            ("<a>&;</a>", "line 1, column 4: a reference has no name"),
            ("<!-- x", "line 1, column 1: a comment is never closed"),
            (
                "<![CDATA[ x",
                "line 1, column 1: a CDATA section is never closed",
            ),
            (
                "<?a x",
                "line 1, column 1: a processing instruction is never closed",
            ),
            (
                "<!DOCTYPE a [",
                "line 1, column 1: a declaration is never closed",
            ),
            (
                "<?xml version=1?>",
                "line 1, column 15: an attribute value needs quotes",
            ),
        ] {
            assert_eq!(error(src), message, "{src}");
        }
    }

    #[test]
    fn nothing_comes_after_an_error() {
        let mut reader = Reader::new("<a></b><c/>");
        assert!(matches!(reader.nth(1), Some(Err(_))));
        assert!(reader.next().is_none());
    }

    #[test]
    fn nesting_is_bounded_without_recursion() {
        let deep = "<a>".repeat(MAX_DEPTH + 1);
        assert_eq!(
            error(&deep),
            format!(
                "line 1, column {}: elements are nested too deeply",
                MAX_DEPTH * 3 + 1
            )
        );
        let allowed = format!("{}{}", "<a>".repeat(MAX_DEPTH), "</a>".repeat(MAX_DEPTH));
        assert!(events(&allowed).is_ok());
        assert!(events(&"<a>".repeat(1_000_000)).is_err());
    }

    /// Every cut of every document, and documents with bytes overwritten by a
    /// seeded generator: the parser ends with an event or an error, no panic.
    #[test]
    fn truncated_and_corrupted_input_never_panics() {
        let documents = [
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><!DOCTYPE a [<!ENTITY e \"x\"><!-- c -->]>\
             <d:a xmlns:d=\"DAV:\" k='v&amp;'><b/><![CDATA[x]]>t&#x41;&e;<?p q?></d:a>",
            "<D:multistatus xmlns:D=\"DAV:\"><D:response><D:href>/a%20b</D:href></D:response>\
             </D:multistatus>",
            "<a>é€😀<b c=\"é\"/></a>",
        ];
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let alphabet = b"<>&;/!?-[]\"'= #x\n";
        for document in documents {
            for cut in 0..=document.len() {
                if document.is_char_boundary(cut) {
                    let _ = events(&document[..cut]);
                }
            }
            for _ in 0..3000 {
                let mut bytes = document.as_bytes().to_vec();
                for _ in 0..1 + next() % 4 {
                    let at = (next() % bytes.len() as u64) as usize;
                    bytes[at] = if next() % 2 == 0 {
                        alphabet[(next() % alphabet.len() as u64) as usize]
                    } else {
                        next() as u8
                    };
                }
                let _ = events(&String::from_utf8_lossy(&bytes));
            }
        }
    }
}
