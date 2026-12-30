//! Three-way merge of texts by line (ADR-0032). Changes to different lines
//! are all kept; where both sides changed the same lines, the newer side wins.
//! Lines keep their terminators, so line endings survive the merge; whether
//! the text ends with one is merged apart from its last line.

use std::collections::HashMap;

/// One of the two sides of a merge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Local,
    Remote,
}

/// Replaces `base[start..end]` with `lines`; `start == end` is an insertion.
struct Hunk<'a> {
    start: usize,
    end: usize,
    lines: Vec<&'a str>,
}

impl Hunk<'_> {
    fn is_insertion(&self) -> bool {
        self.start == self.end
    }
}

/// Merges `local` and `remote`, both derived from `base`. `newer` wins the
/// lines both sides changed, whichever side is local.
pub fn merge(base: &str, local: &str, remote: &str, newer: Side) -> String {
    // A last line without its terminator is another line than the same one with
    // a line after it: two appends would be edits of it, or run into each other.
    let texts = [base, local, remote];
    let ending = if texts.iter().any(|text| text.contains("\r\n")) {
        "\r\n"
    } else {
        "\n"
    };
    let ends = texts.map(|text| text.is_empty() || text.ends_with('\n'));
    let [base, local, remote] = [0, 1, 2].map(|i| match ends[i] {
        true => texts[i].to_owned(),
        false => format!("{}{ending}", texts[i]),
    });
    let mut merged = merge_lines(&base, &local, &remote, newer);
    // The side that changed it since the base; both can only have changed it alike.
    let ends = if ends[1] == ends[0] { ends[2] } else { ends[1] };
    if !ends {
        let end = merged.strip_suffix('\n').unwrap_or(&merged);
        merged.truncate(end.strip_suffix('\r').unwrap_or(end).len());
    }
    merged
}

/// `merge` for texts whose lines all have their terminator.
fn merge_lines(base: &str, local: &str, remote: &str, newer: Side) -> String {
    let base: Vec<&str> = base.split_inclusive('\n').collect();
    let mut hunks: Vec<(Side, Hunk)> = Vec::new();
    for (side, text) in [(Side::Local, local), (Side::Remote, remote)] {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        hunks.extend(diff(&base, &lines).into_iter().map(|h| (side, h)));
    }
    // Insertions sort before an edit starting at the same line.
    hunks.sort_by_key(|(_, h)| (h.start, !h.is_insertion()));

    let mut out = String::new();
    let mut cursor = 0;
    let mut i = 0;
    while i < hunks.len() {
        let (side, hunk) = &hunks[i];
        let start = hunk.start;
        out.extend(base[cursor..start].iter().copied());
        if hunk.is_insertion() {
            // Both sides inserting at one spot keep both, the older first.
            let twin = hunks
                .get(i + 1)
                .filter(|(s, h)| s != side && h.is_insertion() && h.start == start);
            match twin {
                Some((_, other)) if other.lines != hunk.lines => {
                    let (older, newer) = if *side == newer {
                        (other, hunk)
                    } else {
                        (hunk, other)
                    };
                    out.extend(older.lines.iter().copied());
                    out.extend(newer.lines.iter().copied());
                    i += 2;
                }
                Some(_) => {
                    out.extend(hunk.lines.iter().copied());
                    i += 2;
                }
                None => {
                    out.extend(hunk.lines.iter().copied());
                    i += 1;
                }
            }
            cursor = start;
            continue;
        }
        // A cluster: hunks chained by overlap, resolved as one region.
        let mut end = hunk.end;
        let mut j = i + 1;
        while j < hunks.len() && hunks[j].1.start < end {
            end = end.max(hunks[j].1.end);
            j += 1;
        }
        let cluster = &hunks[i..j];
        let wins = if cluster.iter().any(|(s, _)| *s == newer) {
            newer
        } else {
            cluster[0].0
        };
        let mut at = start;
        for (_, h) in cluster.iter().filter(|(s, _)| *s == wins) {
            out.extend(base[at..h.start].iter().copied());
            out.extend(h.lines.iter().copied());
            at = h.end;
        }
        out.extend(base[at..end].iter().copied());
        cursor = end;
        i = j;
    }
    out.extend(base[cursor..].iter().copied());
    out
}

/// The hunks turning `old` into `new`, from a longest common subsequence of
/// the lines between their shared head and tail.
fn diff<'a>(old: &[&str], new: &[&'a str]) -> Vec<Hunk<'a>> {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (o, n) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);

    let mut hunks: Vec<Hunk> = Vec::new();
    let mut open = (0, 0); // where the old and new lines after the last match start
    let end = (o.len(), n.len());
    for (a, b) in common_lines(o, n).into_iter().chain([end]) {
        if (a, b) != open {
            hunks.push(Hunk {
                start: head + open.0,
                end: head + a,
                lines: n[open.1..b].to_vec(),
            });
        }
        open = (a + 1, b + 1);
    }
    hunks
}

/// The largest table of `common_in` (4 MB); more lines are split first.
const MAX_TABLE: usize = 1 << 20;

/// A longest common subsequence of the lines of `old` and `new`: the indices
/// of each pair, ascending.
fn common_lines<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(usize, usize)> {
    // Numbers compare faster than lines.
    let mut numbers: HashMap<&str, u32> = HashMap::new();
    let mut number = |lines: &[&'a str]| -> Vec<u32> {
        (lines.iter())
            .map(|line| {
                let next = numbers.len() as u32;
                *numbers.entry(line).or_insert(next)
            })
            .collect()
    };
    let (old, new) = (number(old), number(new));
    let mut pairs = Vec::new();
    common_in(&old, &new, (0, 0), &mut pairs);
    pairs
}

/// Adds the pairs of `common_lines` to `pairs`, `at` being where `old` and
/// `new` start. Memory grows with the number of lines, not its square
/// (Hirschberg): `old` is halved, and `new` where both halves have most in
/// common, until a table fits.
fn common_in(old: &[u32], new: &[u32], at: (usize, usize), pairs: &mut Vec<(usize, usize)>) {
    // Halves of an edited text are often equal, which needs no table.
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    pairs.extend((0..head).map(|i| (at.0 + i, at.1 + i)));
    let (old, new, at) = (&old[head..], &new[head..], (at.0 + head, at.1 + head));
    if old.is_empty() || new.is_empty() {
        return;
    }
    if old.len() > 1 && (old.len() + 1).saturating_mul(new.len() + 1) > MAX_TABLE {
        let half = old.len() / 2;
        let before = common_lengths(old[..half].iter(), new.iter());
        let after = common_lengths(old[half..].iter().rev(), new.iter().rev());
        let split = (0..=new.len())
            .max_by_key(|&b| before[b] + after[new.len() - b])
            .unwrap_or(0);
        common_in(&old[..half], &new[..split], at, pairs);
        let rest = (at.0 + half, at.1 + split);
        common_in(&old[half..], &new[split..], rest, pairs);
        return;
    }
    // lcs[a][b]: common length of old[a..] and new[b..].
    let width = new.len() + 1;
    let mut lcs = vec![0u32; (old.len() + 1) * width];
    for a in (0..old.len()).rev() {
        for b in (0..new.len()).rev() {
            lcs[a * width + b] = if old[a] == new[b] {
                lcs[(a + 1) * width + b + 1] + 1
            } else {
                lcs[(a + 1) * width + b].max(lcs[a * width + b + 1])
            };
        }
    }
    let (mut a, mut b) = (0, 0);
    while a < old.len() && b < new.len() {
        if old[a] == new[b] {
            pairs.push((at.0 + a, at.1 + b));
            (a, b) = (a + 1, b + 1);
        } else if lcs[(a + 1) * width + b] >= lcs[a * width + b + 1] {
            a += 1;
        } else {
            b += 1;
        }
    }
}

/// `lengths[b]`: the common length of all of `old` and the first `b` of `new`.
fn common_lengths<'a>(
    old: impl Iterator<Item = &'a u32>,
    new: impl ExactSizeIterator<Item = &'a u32> + Clone,
) -> Vec<u32> {
    let mut lengths = vec![0u32; new.len() + 1];
    for line in old {
        let mut diagonal = 0; // of the row before, one to the left
        for (b, other) in new.clone().enumerate() {
            let above = lengths[b + 1];
            lengths[b + 1] = if line == other {
                diagonal + 1
            } else {
                above.max(lengths[b])
            };
            diagonal = above;
        }
    }
    lengths
}

#[cfg(test)]
mod tests {
    use super::*;
    use Side::{Local, Remote};

    #[test]
    fn edits_on_different_lines_are_all_kept() {
        let base = "a\nb\nc\nd\n";
        assert_eq!(
            merge(base, "A\nb\nc\nd\n", "a\nb\nc\nD\n", Local),
            "A\nb\nc\nD\n"
        );
        assert_eq!(
            merge(base, "a\nb\nc\nd\ne\n", "x\na\nb\nc\nd\n", Remote),
            "x\na\nb\nc\nd\ne\n"
        );
    }

    #[test]
    fn unchanged_side_takes_the_other() {
        assert_eq!(merge("a\nb\n", "a\nb\n", "a\nB\n", Local), "a\nB\n");
        assert_eq!(merge("a\nb\n", "a\nB\n", "a\nb\n", Remote), "a\nB\n");
    }

    #[test]
    fn same_lines_take_the_newer_side_whichever_is_local() {
        let base = "a\nb\nc\n";
        assert_eq!(merge(base, "a\nL\nc\n", "a\nR\nc\n", Local), "a\nL\nc\n");
        assert_eq!(merge(base, "a\nL\nc\n", "a\nR\nc\n", Remote), "a\nR\nc\n");
        // Swapping the sides and the newer side gives the same text.
        assert_eq!(merge(base, "a\nR\nc\n", "a\nL\nc\n", Local), "a\nR\nc\n");
    }

    #[test]
    fn overlapping_hunks_of_different_sizes_take_the_newer_whole() {
        let base = "a\nb\nc\nd\n";
        let local = "a\nX\nd\n"; // b, c -> X
        let remote = "a\nb\nY\nd\n"; // c -> Y
        assert_eq!(merge(base, local, remote, Local), "a\nX\nd\n");
        assert_eq!(merge(base, local, remote, Remote), "a\nb\nY\nd\n");
    }

    #[test]
    fn insertions_at_the_same_spot_are_both_kept_older_first() {
        let base = "a\nb\n";
        assert_eq!(
            merge(base, "a\nL\nb\n", "a\nR\nb\n", Remote),
            "a\nL\nR\nb\n"
        );
        assert_eq!(merge(base, "a\nL\nb\n", "a\nR\nb\n", Local), "a\nR\nL\nb\n");
        assert_eq!(merge(base, "a\nS\nb\n", "a\nS\nb\n", Local), "a\nS\nb\n");
    }

    #[test]
    fn insertion_next_to_an_edit_is_kept() {
        assert_eq!(merge("a\nb\n", "a\nN\nb\n", "a\nB\n", Remote), "a\nN\nB\n");
    }

    #[test]
    fn deletion_against_an_edit_takes_the_newer_side() {
        let base = "a\nb\nc\n";
        assert_eq!(merge(base, "a\nc\n", "a\nB\nc\n", Local), "a\nc\n");
        assert_eq!(merge(base, "a\nc\n", "a\nB\nc\n", Remote), "a\nB\nc\n");
    }

    #[test]
    fn deletion_on_one_side_and_edit_elsewhere_are_both_kept() {
        assert_eq!(merge("a\nb\nc\n", "b\nc\n", "a\nb\nC\n", Local), "b\nC\n");
    }

    #[test]
    fn empty_base_keeps_both_sides() {
        assert_eq!(merge("", "L\n", "R\n", Remote), "L\nR\n");
        assert_eq!(merge("", "", "R\n", Local), "R\n");
        assert_eq!(merge("", "", "", Local), "");
    }

    #[test]
    fn lines_added_on_both_sides_after_an_unterminated_last_line_are_both_kept() {
        // As a Note is typed: no line break at its end.
        assert_eq!(merge("a", "a\nL", "a\nR", Remote), "a\nL\nR");
        assert_eq!(merge("a", "a\nL", "a\nR", Local), "a\nR\nL");
        assert_eq!(merge("a\n", "a\nL", "a\nR", Remote), "a\nL\nR");
        assert_eq!(merge("", "L", "R", Remote), "L\nR");
        assert_eq!(merge("a\nb", "A\nb", "a\nb\nR", Remote), "A\nb\nR");
        assert_eq!(
            merge("a\r\nb", "a\r\nb\r\nL", "a\r\nb\r\nR", Remote),
            "a\r\nb\r\nL\r\nR"
        );
    }

    #[test]
    fn long_texts_merge_as_short_ones_do_in_little_memory() {
        // Edited at both ends, which leaves all lines between to compare.
        let base: String = (0..2000).map(|i| format!("line {i}\n")).collect();
        let edit = |text: &str, from: &str, to: &str| text.replace(from, to);
        let local = edit(&edit(&base, "line 0\n", "L\n"), "line 1500\n", "");
        let remote = edit(&edit(&base, "line 1000\n", "R\n"), "line 1999\n", "end\n");
        let both = edit(&edit(&local, "line 1000\n", "R\n"), "line 1999\n", "end\n");
        assert_eq!(merge(&base, &local, &remote, Local), both);
        assert_eq!(merge(&base, &remote, &local, Remote), both);
    }

    #[test]
    fn splitting_the_lines_finds_as_many_in_common() {
        let mut random = 7u32;
        let mut lines = |count: usize| -> Vec<u32> {
            (0..count)
                .map(|_| {
                    random = random.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    random >> 16 & 7
                })
                .collect()
        };
        let (old, new) = (lines(1500), lines(1400));
        let mut pairs = Vec::new();
        common_in(&old, &new, (0, 0), &mut pairs);
        assert!((old.len() + 1) * (new.len() + 1) > MAX_TABLE);
        assert!(pairs.is_sorted_by(|a, b| a.0 < b.0 && a.1 < b.1));
        assert!(pairs.iter().all(|&(a, b)| old[a] == new[b]));
        let longest = common_lengths(old.iter(), new.iter())[new.len()];
        assert_eq!(pairs.len(), longest as usize);
    }

    #[test]
    fn missing_trailing_newline_is_merged_apart_from_the_last_line() {
        assert_eq!(merge("a\nb", "A\nb", "a\nb", Local), "A\nb");
        assert_eq!(merge("a\nb", "a\nb\n", "A\nb", Local), "A\nb\n");
        assert_eq!(merge("a\nb", "a\nb\n", "A\nb", Remote), "A\nb\n");
        assert_eq!(merge("a\nb", "a\nb\n", "a\nb", Local), "a\nb\n");
    }

    #[test]
    fn line_endings_are_preserved() {
        let base = "a\r\nb\r\nc\r\n";
        assert_eq!(
            merge(base, "A\r\nb\r\nc\r\n", "a\r\nb\r\nC\r\n", Local),
            "A\r\nb\r\nC\r\n"
        );
        assert_eq!(
            merge("a\nb\n", "a\nb\nc\r\n", "A\nb\n", Local),
            "A\nb\nc\r\n"
        );
    }
}
