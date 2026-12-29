//! Canonical decomposition (NFD) and combining marks, which Search and the
//! Library fold accents with (ADR-0017). The tables are generated from the
//! Unicode Character Database by `scripts/unicode-tables.py`.

mod tables;

use tables::{BLOCK, COVERED, ENTRIES, POOL, STAGE1, STAGE2, TAIL};

/// The longest canonical decomposition of one code point, in chars.
const MAX_PIECES: usize = 4;

/// What the tables know about a code point; see the header of `tables.rs`.
#[derive(Clone, Copy)]
struct Entry(u32);

impl Entry {
    fn of(c: char) -> Entry {
        // Nothing below U+00C0 decomposes, and nothing below U+0300 is a mark.
        if c < '\u{C0}' {
            return Entry(0);
        }
        let cp = c as u32;
        let slot = if cp < COVERED {
            cp
        } else if cp >= TAIL {
            COVERED + cp - TAIL
        } else {
            return Entry(0);
        } as usize;
        // `STAGE1` ends at the last block of `TAIL`; the rest of plane 14 has none.
        let Some(&block) = STAGE1.get(slot / BLOCK) else {
            return Entry(0);
        };
        Entry(ENTRIES[STAGE2[block as usize * BLOCK + slot % BLOCK] as usize])
    }

    fn combining_class(self) -> u8 {
        self.0 as u8
    }

    fn is_mark(self) -> bool {
        self.0 >> 8 & 1 == 1
    }

    /// The full decomposition, empty when there is none.
    fn decomposition(self) -> &'static [char] {
        &POOL[(self.0 >> 12) as usize..][..(self.0 >> 9 & 0b111) as usize]
    }
}

/// The canonical combining class of `c`: 0 for starters, else the rank by
/// which NFD orders the marks that follow one another.
pub fn combining_class(c: char) -> u8 {
    Entry::of(c).combining_class()
}

/// Whether `c` is a combining mark: general category Mn, Mc or Me.
pub fn is_combining_mark(c: char) -> bool {
    Entry::of(c).is_mark()
}

/// `chars` in Normalization Form D: every char fully decomposed, and the
/// marks of each run put in canonical order. Lazy, and it allocates only for a
/// run (a char and the marks after it) of more than `RUN_INLINE` chars.
pub fn nfd<I: IntoIterator<Item = char>>(chars: I) -> Nfd<I::IntoIter> {
    Nfd {
        chars: chars.into_iter(),
        pieces: Pieces::default(),
        starter: None,
        run: Run::default(),
        emitted: 0,
    }
}

/// The iterator of [`nfd`].
///
/// It reads one run at a time: a char and the marks after it, up to the next
/// starter, which waits in `starter` for the next run.
pub struct Nfd<I> {
    chars: I,
    pieces: Pieces,
    starter: Option<char>,
    run: Run,
    /// How much of `run` has been returned.
    emitted: usize,
}

impl<I: Iterator<Item = char>> Nfd<I> {
    /// The next char of the text with every char decomposed.
    fn next_decomposed(&mut self) -> Option<char> {
        loop {
            if let Some(c) = self.pieces.next() {
                return Some(c);
            }
            self.pieces = Pieces::of(self.chars.next()?);
        }
    }
}

impl<I: Iterator<Item = char>> Iterator for Nfd<I> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        if self.emitted == self.run.len() {
            let first = match self.starter.take() {
                Some(c) => c,
                None => self.next_decomposed()?,
            };
            self.run.clear();
            self.emitted = 0;
            self.run.push((combining_class(first), first));
            while let Some(c) = self.next_decomposed() {
                let class = combining_class(c);
                if class == 0 {
                    self.starter = Some(c);
                    break;
                }
                self.run.push((class, c));
            }
            // Stable, so marks of one class keep their order.
            self.run.as_mut_slice().sort_by_key(|&(class, _)| class);
        }
        self.emitted += 1;
        Some(self.run.as_slice()[self.emitted - 1].1)
    }
}

/// The chars one char decomposes to, handed out one by one without a heap.
#[derive(Default)]
struct Pieces {
    chars: [char; MAX_PIECES],
    next: usize,
    len: usize,
}

impl Pieces {
    fn of(c: char) -> Pieces {
        let mut pieces = Pieces::default();
        if let Some(syllable) = hangul_syllable(c) {
            let (leading, vowel, trailing) =
                (syllable / (V * T), syllable % (V * T) / T, syllable % T);
            let jamo = [L_BASE + leading, V_BASE + vowel, T_BASE + trailing];
            // A syllable without a trailing consonant has two jamo.
            let jamo = &jamo[..if trailing == 0 { 2 } else { 3 }];
            for (slot, &j) in pieces.chars.iter_mut().zip(jamo) {
                *slot = char::from_u32(j).unwrap_or(c);
            }
            pieces.len = jamo.len();
            return pieces;
        }
        let decomposition = Entry::of(c).decomposition();
        if decomposition.is_empty() {
            pieces.chars[0] = c;
            pieces.len = 1;
        } else {
            pieces.chars[..decomposition.len()].copy_from_slice(decomposition);
            pieces.len = decomposition.len();
        }
        pieces
    }
}

impl Iterator for Pieces {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        let c = *self.chars[..self.len].get(self.next)?;
        self.next += 1;
        Some(c)
    }
}

// Hangul syllables decompose by arithmetic (Unicode 3.12), not by table.
const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const V: u32 = 21;
const T: u32 = 28;
const SYLLABLES: u32 = 19 * V * T;

/// The index of `c` among the Hangul syllables, if it is one.
fn hangul_syllable(c: char) -> Option<u32> {
    (c as u32).checked_sub(S_BASE).filter(|&s| s < SYLLABLES)
}

/// The chars of a run that has to be sorted: a starter and its marks. Almost
/// always short, so up to `RUN_INLINE` live inline; a longer one moves to the heap.
#[derive(Default)]
struct Run {
    inline: [(u8, char); RUN_INLINE],
    len: usize,
    /// Holds the whole run once it outgrows `inline`.
    spilled: Vec<(u8, char)>,
}

const RUN_INLINE: usize = 6;

impl Run {
    fn len(&self) -> usize {
        self.len
    }

    fn clear(&mut self) {
        self.len = 0;
        self.spilled.clear();
    }

    fn push(&mut self, item: (u8, char)) {
        if self.len < RUN_INLINE {
            self.inline[self.len] = item;
        } else {
            if self.len == RUN_INLINE {
                self.spilled.extend_from_slice(&self.inline);
            }
            self.spilled.push(item);
        }
        self.len += 1;
    }

    fn as_slice(&self) -> &[(u8, char)] {
        if self.len <= RUN_INLINE {
            &self.inline[..self.len]
        } else {
            &self.spilled
        }
    }

    fn as_mut_slice(&mut self) -> &mut [(u8, char)] {
        if self.len <= RUN_INLINE {
            &mut self.inline[..self.len]
        } else {
            &mut self.spilled
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decomposed(text: &str) -> String {
        nfd(text.chars()).collect()
    }

    fn code_points(hex: &str) -> String {
        hex.split(' ')
            .map(|cp| char::from_u32(u32::from_str_radix(cp, 16).unwrap()).unwrap())
            .collect()
    }

    /// Unicode's own NormalizationTest.txt, reduced to its NFD columns.
    #[test]
    fn matches_unicodes_normalization_tests() {
        let cases = include_str!("unicode/nfd-tests.txt")
            .lines()
            .filter(|line| !line.starts_with('#'));
        let mut count = 0;
        for line in cases {
            let (source, expected) = line.split_once(';').unwrap();
            assert_eq!(
                decomposed(&code_points(source)),
                code_points(expected),
                "{source}"
            );
            count += 1;
        }
        assert!(count > 10_000, "{count}");
    }

    #[test]
    fn ascii_passes_through() {
        let text = "Hello, World! ~ 0123456789";
        assert_eq!(decomposed(text), text);
        assert_eq!(decomposed(""), "");
    }

    #[test]
    fn precomposed_letters_split_into_base_and_mark() {
        assert_eq!(decomposed("é"), "e\u{301}");
        // Recursive: ǖ is ü + macron, and ü is u + diaeresis.
        assert_eq!(decomposed("ǖ"), "u\u{308}\u{304}");
        // A singleton: the Angstrom sign is Å.
        assert_eq!(decomposed("\u{212B}"), "A\u{30A}");
    }

    #[test]
    fn hangul_syllables_split_into_jamo() {
        assert_eq!(decomposed("\u{AC00}"), "\u{1100}\u{1161}");
        assert_eq!(decomposed("\u{D55C}"), "\u{1112}\u{1161}\u{11AB}");
        assert_eq!(decomposed("\u{D7A3}"), "\u{1112}\u{1175}\u{11C2}");
        // Just outside the block.
        assert_eq!(decomposed("\u{D7A4}\u{ABFF}"), "\u{D7A4}\u{ABFF}");
    }

    #[test]
    fn marks_are_put_in_canonical_order() {
        // Dot below (220) goes before the acute (230); equal classes keep their order.
        assert_eq!(decomposed("a\u{301}\u{323}"), "a\u{323}\u{301}");
        assert_eq!(decomposed("a\u{301}\u{300}"), "a\u{301}\u{300}");
        // A starter ends the run: the marks don't cross it.
        assert_eq!(decomposed("a\u{301}b\u{323}"), "a\u{301}b\u{323}");
    }

    #[test]
    fn long_runs_of_marks_are_sorted_too() {
        let marks = "\u{301}\u{323}".repeat(500);
        let expected = format!("a{}{}", "\u{323}".repeat(500), "\u{301}".repeat(500));
        assert_eq!(decomposed(&format!("a{marks}")), expected);
    }

    #[test]
    fn combining_classes() {
        assert_eq!(combining_class('a'), 0);
        assert_eq!(combining_class('\u{301}'), 230);
        assert_eq!(combining_class('\u{323}'), 220);
        assert_eq!(combining_class('\u{1D16D}'), 226);
    }

    #[test]
    fn combining_marks() {
        for mark in ['\u{300}', '\u{903}', '\u{20DD}', '\u{E0100}', '\u{1D165}'] {
            assert!(is_combining_mark(mark), "{mark:?}");
        }
        for other in [
            'a',
            'é',
            '1',
            ' ',
            '\u{AC00}',
            '\u{E0001}',
            '\u{10FFFF}',
            '\u{32000}',
        ] {
            assert!(!is_combining_mark(other), "{other:?}");
        }
    }
}
