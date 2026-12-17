//! Tags (App glossary): lowercase names that group Items across Contexts.
//! `/` is reserved for nesting Tags later, so it can't lead, trail or double.

/// Whether `c` may appear in a Tag: `a-z`, `0-9`, `-` or `/`.
fn is_allowed(c: char) -> bool {
    matches!(c, 'a'..='z' | '0'..='9' | '-' | '/')
}

/// Whether `tag` is a valid Tag. There is no length limit.
pub fn is_valid(tag: &str) -> bool {
    !tag.is_empty()
        && tag.chars().all(is_allowed)
        && !tag.starts_with('/')
        && !tag.ends_with('/')
        && !tag.contains("//")
}

/// `text` without the characters a Tag can never contain, for refusing them
/// as they are typed. What is left may still be invalid (`is_valid`), e.g. a
/// lone `/`, since the text may be unfinished.
pub fn strip_forbidden(text: &str) -> String {
    text.chars().filter(|&c| is_allowed(c)).collect()
}

/// Whether every one of `tags` is valid; the check before `set_exactly`.
pub fn all_valid(tags: &[String]) -> bool {
    tags.iter().all(|t| is_valid(t))
}

/// The Tags of an Item whose `current` Tags are set to exactly `wanted` (all
/// valid, see `all_valid`): the ones still wanted stay in place, the new ones
/// follow in the order given, each once.
pub fn set_exactly(current: &[String], wanted: &[String]) -> Vec<String> {
    let mut tags: Vec<String> = current
        .iter()
        .filter(|t| wanted.contains(t))
        .cloned()
        .collect();
    for tag in wanted {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    tags
}

/// The Tags of an Item whose `current` Tags have `new` in the place of `old`.
/// If it carries `new` already, there is one copy, where the first of the two
/// was. Without `old` they stay as they are.
pub fn rename_in(current: &[String], old: &str, new: &str) -> Vec<String> {
    if !current.iter().any(|t| t == old) {
        return current.to_vec();
    }
    let mut tags: Vec<String> = Vec::with_capacity(current.len());
    for tag in current {
        let tag = if tag == old { new } else { tag };
        if !tags.iter().any(|t| t == tag) {
            tags.push(tag.to_owned());
        }
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn setting_tags_removes_keeps_in_place_and_appends_new_in_order() {
        let set = set_exactly(&names(&["a", "b", "c"]), &names(&["z", "c", "a", "y", "z"]));
        assert_eq!(set, ["a", "c", "z", "y"]);
        assert!(set_exactly(&names(&["a"]), &[]).is_empty());
    }

    #[test]
    fn renaming_puts_the_new_name_in_place_once() {
        let renamed = |current: &[&str]| rename_in(&names(current), "b", "z");
        assert_eq!(renamed(&["a", "b", "c"]), ["a", "z", "c"]);
        assert_eq!(renamed(&["z", "a", "b"]), ["z", "a"]);
        assert_eq!(renamed(&["b", "a", "z"]), ["z", "a"]);
        assert_eq!(renamed(&["a", "c"]), ["a", "c"]);
    }

    #[test]
    fn all_valid_refuses_one_bad_tag() {
        assert!(all_valid(&names(&["a", "b/c"])));
        assert!(!all_valid(&names(&["a", "B"])));
    }

    #[test]
    fn valid_tags_use_only_lowercase_digits_dash_and_slash() {
        for tag in ["a", "home", "q3-2026", "work/project-x", "0", "-", "a-/-b"] {
            assert!(is_valid(tag), "{tag}");
        }
    }

    #[test]
    fn forbidden_characters_are_invalid() {
        for tag in ["Home", "two words", "a_b", "a.b", "ä", "a\n", "#tag", " a"] {
            assert!(!is_valid(tag), "{tag:?}");
        }
    }

    #[test]
    fn empty_and_misplaced_slashes_are_invalid() {
        for tag in ["", "/", "/a", "a/", "a//b", "//"] {
            assert!(!is_valid(tag), "{tag:?}");
        }
    }

    #[test]
    fn there_is_no_length_limit() {
        assert!(is_valid(&"a".repeat(10_000)));
    }

    #[test]
    fn stripping_removes_only_forbidden_characters() {
        assert_eq!(strip_forbidden("Work Project_1/x-y!"), "orkroject1/x-y");
        assert_eq!(strip_forbidden("ok/"), "ok/");
    }
}
