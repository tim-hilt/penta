//! What Markdown needs beyond [`penta_base::markdown`] (`interface/markdown.bind`).

use penta_base::markdown::TextRange;
use penta_search::Needle;

pub fn first_match(text: &str, query: &str) -> Option<TextRange> {
    let range = Needle::new(query)?.find_all(text).into_iter().next()?;
    Some(TextRange {
        start: range.start as u32,
        end: range.end as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_match_ignores_case_and_accents_and_counts_utf16_units() {
        let found = first_match("😀 a Café, a CAFE", "cafe").unwrap();
        assert_eq!((found.start, found.end), (5, 9));
        assert!(first_match("tea", "coffee").is_none());
        assert!(first_match("tea", "  ").is_none());
    }
}
