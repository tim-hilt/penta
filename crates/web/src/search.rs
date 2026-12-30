//! What Search finds (`interface/search.bind`), see `penta_search`.

/// A match of Search: UTF-16 offsets `start` up to `end` into the text.
pub struct ArticleMatch {
    pub start: u32,
    pub end: u32,
}

impl From<std::ops::Range<usize>> for ArticleMatch {
    fn from(range: std::ops::Range<usize>) -> Self {
        Self {
            start: range.start as u32,
            end: range.end as u32,
        }
    }
}

/// The first match of `query` in `text`, as UTF-16 offsets.
pub fn first_match(text: &str, query: &str) -> Option<ArticleMatch> {
    let range = penta_search::Needle::new(query)?
        .find_all(text)
        .into_iter()
        .next()?;
    Some(range.into())
}

#[cfg(test)]
mod tests {
    use super::first_match;

    #[test]
    fn finds_the_first_match_ignoring_case_and_accents_in_utf16_units() {
        let found = first_match("😀 a Café, a CAFE", "cafe").unwrap();
        assert_eq!((found.start, found.end), (5, 9));
        assert!(first_match("tea", "coffee").is_none());
        assert!(first_match("tea", "  ").is_none());
    }
}
