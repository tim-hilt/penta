//! Article Text: an Article as the Reader shows it, each link `[text](address)`
//! reduced to its `text`. Markup, Reading Progress and Sync stay in offsets of
//! the Article (Bookmarks ADR-0002); this converts them to and from offsets of
//! the Article Text. All offsets are UTF-16 code units. Everything but links
//! (images, headings, lists, emphasis, code, quotes) stays Markdown.

use penta_base::markdown::parse_description;

/// A link in the Article Text: where its text is, and where it leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLink {
    pub start: u64,
    pub end: u64,
    pub address: String,
}

/// Markdown removed from the Article: `len` units at `article` (an Article
/// offset), `before` being the total removed ahead of it.
#[derive(Debug, Clone, Copy)]
struct Cut {
    article: u64,
    len: u64,
    before: u64,
}

impl Cut {
    /// Where the removal is in the Article Text.
    fn at(self) -> u64 {
        self.article - self.before
    }
}

/// The Article Text of an Article, with its links and the conversions between
/// its offsets and the Article's.
#[derive(Debug, Clone, Default)]
pub struct ArticleText {
    article: String,
    text: String,
    links: Vec<TextLink>,
    cuts: Vec<Cut>,
}

impl ArticleText {
    pub fn new(article: &str) -> Self {
        let units: Vec<u16> = article.encode_utf16().collect();
        let mut text: Vec<u16> = Vec::with_capacity(units.len());
        let (mut links, mut cuts) = (Vec::new(), Vec::new());
        let mut taken = 0;
        let mut removed = 0;
        // Links come in order, apart, each with some text.
        for link in parse_description(article).links {
            let (start, text_start) = (link.start as usize, link.text_start as usize);
            let (text_end, end) = (link.text_end as usize, link.end as usize);
            text.extend_from_slice(&units[taken..start]);
            for (article, len) in [(start, text_start - start), (text_end, end - text_end)] {
                if len == 0 {
                    continue;
                }
                cuts.push(Cut {
                    article: article as u64,
                    len: len as u64,
                    before: removed,
                });
                removed += len as u64;
            }
            let first = text.len() as u64;
            text.extend_from_slice(&units[text_start..text_end]);
            links.push(TextLink {
                start: first,
                end: text.len() as u64,
                address: link.target,
            });
            taken = end;
        }
        text.extend_from_slice(&units[taken..]);
        Self {
            article: article.to_owned(),
            text: String::from_utf16_lossy(&text),
            links,
            cuts,
        }
    }

    /// The Article with each link reduced to its text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The links, as ranges of the Article Text, in order.
    pub fn links(&self) -> &[TextLink] {
        &self.links
    }

    /// The Article Text offset of the Article `offset`. An offset inside a
    /// removed link marker is where the marker was.
    pub fn text_offset(&self, offset: u64) -> u64 {
        let ahead = self.cuts.partition_point(|c| c.article < offset);
        match ahead.checked_sub(1).map(|i| self.cuts[i]) {
            Some(cut) if offset < cut.article + cut.len => cut.at(),
            Some(cut) => offset - (cut.before + cut.len),
            None => offset,
        }
    }

    /// The Article offset of the Article Text `offset`: after the link markers
    /// removed there, as the start of a range or a spot is.
    pub fn article_offset(&self, offset: u64) -> u64 {
        self.article_offset_before(offset, |at| at <= offset)
    }

    /// The Article offsets of the Article Text range `start` up to `end`, which
    /// holds the link text it covers but no marker at either end.
    pub fn article_range(&self, start: u64, end: u64) -> (u64, u64) {
        (
            self.article_offset(start),
            self.article_offset_before(end, |at| at < end),
        )
    }

    /// The Article's text over the Article Text range `start` up to `end`.
    pub fn quote(&self, start: u64, end: u64) -> String {
        let (start, end) = self.article_range(start, end);
        let units: Vec<u16> = self.article.encode_utf16().collect();
        let end = (end as usize).min(units.len());
        let start = (start as usize).min(end);
        String::from_utf16_lossy(&units[start..end])
    }

    /// `offset` plus the markers removed at positions where `counts` says so.
    fn article_offset_before(&self, offset: u64, counts: impl Fn(u64) -> bool) -> u64 {
        let ahead = self.cuts.partition_point(|c| counts(c.at()));
        offset
            + ahead
                .checked_sub(1)
                .map_or(0, |i| self.cuts[i].before + self.cuts[i].len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(text: &str, start: u64, end: u64) -> String {
        let units: Vec<u16> = text.encode_utf16().collect();
        String::from_utf16(&units[start as usize..end as usize]).unwrap()
    }

    #[test]
    fn a_link_is_reduced_to_its_text_and_is_a_range_with_its_address() {
        let article = "See [the **docs**](https://x.test/a) and [more](https://x.test/b).\n";
        let at = ArticleText::new(article);
        assert_eq!(at.text(), "See the **docs** and more.\n");
        let links: Vec<_> = at
            .links()
            .iter()
            .map(|l| (units(at.text(), l.start, l.end), l.address.as_str()))
            .collect();
        assert_eq!(
            links,
            [
                ("the **docs**".to_owned(), "https://x.test/a"),
                ("more".to_owned(), "https://x.test/b")
            ]
        );
    }

    #[test]
    fn a_bare_address_is_a_link_and_offsets_stay() {
        let article = "😀 see https://x.test/a, and [b](https://y.test) (https://z.test).";
        let at = ArticleText::new(article);
        assert_eq!(
            at.text(),
            "😀 see https://x.test/a, and b (https://z.test)."
        );
        let links: Vec<_> = at
            .links()
            .iter()
            .map(|l| (units(at.text(), l.start, l.end), l.address.as_str()))
            .collect();
        assert_eq!(
            links,
            [
                ("https://x.test/a".to_owned(), "https://x.test/a"),
                ("b".to_owned(), "https://y.test"),
                ("https://z.test".to_owned(), "https://z.test")
            ]
        );
        let n = at.text().encode_utf16().count() as u64;
        for start in 0..n {
            for end in start + 1..=n {
                let (a, b) = at.article_range(start, end);
                assert_eq!((at.text_offset(a), at.text_offset(b)), (start, end));
            }
        }
        assert_eq!(at.quote(7, 23), "https://x.test/a");
    }

    #[test]
    fn a_bare_address_running_into_a_link_stays_apart() {
        let at = ArticleText::new("https://x.test/[b](https://y.test)");
        assert_eq!(at.text(), "https://x.test/b");
        assert_eq!(at.links().len(), 2);
    }

    #[test]
    fn images_and_text_without_links_are_left_alone() {
        let article =
            "# Title\n\n![a fox](https://x.test/f.png)\n\n- *item* `[x](y)`\n\n```\n[a](b)\n```\n";
        let at = ArticleText::new(article);
        assert_eq!(at.text(), article);
        assert!(at.text().contains("![a fox](https://x.test/f.png)"));
        assert_eq!(ArticleText::new("plain").text(), "plain");
        assert!(ArticleText::new("plain").links().is_empty());
        assert_eq!(ArticleText::new("").text(), "");
    }

    #[test]
    fn offsets_convert_both_ways_after_an_emoji() {
        // 😀 is two units; "[a](u)" is 6 units for the one of "a".
        let article = "😀 [a](u) b";
        let at = ArticleText::new(article);
        assert_eq!(at.text(), "😀 a b");
        // Article: 😀=0..2, ' '=2, '['=3, 'a'=4, ']('=5..7, 'u'=7, ')'=8, ' '=9, 'b'=10
        assert_eq!(at.text_offset(4), 3);
        assert_eq!(at.text_offset(10), 5);
        assert_eq!(at.text_offset(0), 0);
        assert_eq!(at.text_offset(11), 6);
        assert_eq!(at.article_offset(3), 4);
        assert_eq!(at.article_offset(5), 10);
        assert_eq!(at.article_offset(6), 11);
        assert_eq!(at.article_offset(0), 0);
    }

    #[test]
    fn an_article_offset_inside_a_removed_marker_is_where_it_was() {
        let at = ArticleText::new("a [bc](http://x) d");
        assert_eq!(at.text(), "a bc d");
        // '[' is 2, "bc" 3..5, "](http://x)" 5..16.
        for inside in [6, 9, 15] {
            assert_eq!(at.text_offset(inside), 4, "{inside}");
        }
        assert_eq!(at.text_offset(5), 4);
        assert_eq!(at.text_offset(16), 4);
        assert_eq!(at.text_offset(2), 2);
        assert_eq!(at.text_offset(3), 2);
    }

    #[test]
    fn a_range_covers_link_text_but_no_marker_at_its_ends() {
        let article = "a [bc](http://x) d";
        let at = ArticleText::new(article);
        // Over exactly the link: "bc".
        assert_eq!(at.article_range(2, 4), (3, 5));
        assert_eq!(at.quote(2, 4), "bc");
        // Across it: "a bc d".
        assert_eq!(at.article_range(0, 6), (0, 18));
        assert_eq!(at.quote(1, 5), " [bc](http://x) ");
        // From the text before to the end of the link.
        assert_eq!(at.quote(0, 4), "a [bc");
        // From the link on.
        assert_eq!(at.quote(4, 6), " d");
    }

    #[test]
    fn a_range_round_trips_to_the_same_article_text_range() {
        let at = ArticleText::new("😀 [a](u) b [cd](https://x.test) e");
        let n = at.text().encode_utf16().count() as u64;
        for start in 0..n {
            for end in start + 1..=n {
                let (a, b) = at.article_range(start, end);
                assert_eq!((at.text_offset(a), at.text_offset(b)), (start, end));
            }
        }
    }

    #[test]
    fn broken_links_stay_text() {
        let article = "[a](b\n[c] (d)\n[](e) [f]()";
        let at = ArticleText::new(article);
        assert!(at.text().starts_with("[a](b\n[c] (d)\n"));
        assert!(at.links().iter().all(|l| l.start < l.end));
    }
}
