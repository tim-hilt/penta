//! What Search finds (`interface/search.bind`), see `penta_search`.

use crate::bookmarks::ArticleMatch;

/// The first match of `query` in `text`, as UTF-16 offsets.
pub fn first_match(text: &str, query: &str) -> Option<ArticleMatch> {
    let range = penta_search::Needle::new(query)?
        .find_all(text)
        .into_iter()
        .next()?;
    Some(ArticleMatch {
        start: range.start as u32,
        end: range.end as u32,
    })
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
