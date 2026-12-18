//! Where an EPUB Place is as a fraction of the Book's text, and back, for
//! Scrubbing (GLOSSARY.md). Counted in characters, as Reading Progress is, so a
//! fraction never depends on which Chapters the client has laid out.

/// The characters before `offset` into spine item `spine_index`, given the
/// characters of each spine item (`epub::Epub::characters`). An offset past
/// its item counts as its end.
pub(crate) fn characters_before(characters: &[u64], spine_index: u32, offset: u64) -> u64 {
    let before: u64 = characters.iter().take(spine_index as usize).sum();
    let in_item = characters
        .get(spine_index as usize)
        .map_or(0, |&n| offset.min(n));
    before + in_item
}

/// How far through the text `offset` into spine item `spine_index` is: 0 at
/// the start, 1 at the end; 0 for a Book without text.
pub fn fraction(characters: &[u64], spine_index: u32, offset: u64) -> f64 {
    let total: u64 = characters.iter().sum();
    if total == 0 {
        return 0.0;
    }
    characters_before(characters, spine_index, offset) as f64 / total as f64
}

/// The spine item and offset `fraction` of the way through the text, clamped to
/// 0...1: in the item holding that character, never an empty one. The start for
/// a Book without text.
pub fn position_at(characters: &[u64], fraction: f64) -> (u32, u64) {
    let total: u64 = characters.iter().sum();
    let target = (fraction.clamp(0.0, 1.0) * total as f64).round() as u64;
    let mut before = 0;
    let mut last = None;
    for (index, &length) in characters.iter().enumerate() {
        if length == 0 {
            continue;
        }
        if target < before + length {
            return (index as u32, target - before);
        }
        before += length;
        last = Some((index as u32, length));
    }
    last.unwrap_or((0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fraction_counts_the_characters_before_the_place() {
        let characters = [100, 0, 300];
        assert_eq!(fraction(&characters, 0, 0), 0.0);
        assert_eq!(fraction(&characters, 0, 50), 0.125);
        assert_eq!(fraction(&characters, 2, 100), 0.5);
        assert_eq!(fraction(&characters, 2, 300), 1.0);
    }

    #[test]
    fn an_offset_past_its_item_counts_as_its_end() {
        assert_eq!(fraction(&[100, 100], 0, 500), 0.5);
        assert_eq!(fraction(&[100, 100], 7, 0), 1.0);
    }

    #[test]
    fn a_book_without_text_is_at_its_start() {
        assert_eq!(fraction(&[0, 0], 1, 0), 0.0);
        assert_eq!(position_at(&[0, 0], 0.5), (0, 0));
        assert_eq!(position_at(&[], 0.5), (0, 0));
    }

    #[test]
    fn a_fraction_lands_in_the_item_holding_its_character() {
        let characters = [100, 0, 300];
        assert_eq!(position_at(&characters, 0.0), (0, 0));
        assert_eq!(position_at(&characters, 0.125), (0, 50));
        assert_eq!(
            position_at(&characters, 0.25),
            (2, 0),
            "never in the empty item"
        );
        assert_eq!(position_at(&characters, 0.5), (2, 100));
        assert_eq!(position_at(&characters, 1.0), (2, 300));
    }

    #[test]
    fn fractions_outside_the_book_are_clamped() {
        assert_eq!(position_at(&[100, 100], -1.0), (0, 0));
        assert_eq!(position_at(&[100, 100], 2.0), (1, 100));
        assert_eq!(position_at(&[100, 100], f64::NAN), (0, 0));
    }

    #[test]
    fn a_position_reads_back_as_its_fraction() {
        let characters = [120, 7, 0, 4000, 33];
        for step in 0..=100 {
            let wanted = f64::from(step) / 100.0;
            let (spine, offset) = position_at(&characters, wanted);
            let total = 4160.0;
            assert!((fraction(&characters, spine, offset) - wanted).abs() <= 0.5 / total);
        }
    }
}
