use std::borrow::Cow;

use crate::unicode_data::{CASE_IGNORABLE, CASED, LOWERCASE};

/// Lowercase with CPython 3.12's Unicode tables, borrowing unchanged names.
pub(crate) fn lowercase(source: &str) -> Cow<'_, str> {
    if source.is_ascii() {
        return if source.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(source.to_ascii_lowercase())
        } else {
            Cow::Borrowed(source)
        };
    }
    lowercase_non_ascii(source)
}

fn lowercase_non_ascii(source: &str) -> Cow<'_, str> {
    // U+0130 is the only expanding mapping. The table covers single-character mappings.
    let Some(start) = source.find(|c| c == 'İ' || lowercase_character(c) != c) else {
        return Cow::Borrowed(source);
    };
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..start]);
    for (offset, character) in source[start..].char_indices() {
        match character {
            'İ' => result.push_str("i\u{307}"),
            'Σ' if is_final_sigma(source, start + offset) => result.push('ς'),
            _ => result.push(lowercase_character(character)),
        }
    }
    Cow::Owned(result)
}

/// Sigma is final if only its left neighbor is cased, skipping case-ignorable characters.
fn is_final_sigma(source: &str, index: usize) -> bool {
    fn cased_neighbor(mut chars: impl Iterator<Item = char>) -> bool {
        chars
            .find(|&c| !contains(CASE_IGNORABLE, c))
            .is_some_and(|c| contains(CASED, c))
    }

    cased_neighbor(source[..index].chars().rev())
        && !cased_neighbor(source[index + 'Σ'.len_utf8()..].chars())
}

/// Apply a single-character mapping. The caller handles expansion and final sigma.
fn lowercase_character(character: char) -> char {
    if character.is_ascii() {
        return character.to_ascii_lowercase();
    }
    let codepoint = u32::from(character);
    let index = LOWERCASE.partition_point(|&(start, _, _, _)| start <= codepoint);
    if let Some(&(start, end, step, offset)) = LOWERCASE[..index].last()
        && codepoint <= end
        && (codepoint - start) % step == 0
    {
        return codepoint
            .checked_add_signed(offset)
            .and_then(char::from_u32)
            .expect("generated lowercase mappings produce valid Unicode scalars");
    }
    character
}

/// Test membership in sorted, non-overlapping inclusive Unicode ranges.
fn contains(ranges: &[(u32, u32)], character: char) -> bool {
    let codepoint = u32::from(character);
    let index = ranges.partition_point(|&(_, end)| end < codepoint);
    ranges
        .get(index)
        .is_some_and(|&(start, _)| start <= codepoint)
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use crate::unicode;

    #[test]
    fn unchanged_names_borrow_the_input() {
        for name in ["", "metadata", "café", "οσ", "ος", "\u{1c89}"] {
            assert!(matches!(unicode::lowercase(name), Cow::Borrowed(s) if s == name));
        }
    }

    #[test]
    fn contextual_sigma() {
        assert_eq!(unicode::lowercase("ΟΣ"), "ος");
        assert_eq!(unicode::lowercase("ΟΣΑ"), "οσα");
        assert_eq!(unicode::lowercase("ΟΣ'"), "ος'");
        assert_eq!(unicode::lowercase("ΟΣ'Α"), "οσ'α");
        assert_eq!(unicode::lowercase("Ο\u{301}Σ\u{301}"), "ο\u{301}ς\u{301}");
        assert_eq!(unicode::lowercase("ο\u{301}Σ"), "ο\u{301}ς");
        assert_eq!(unicode::lowercase("\u{345}Σ"), "\u{345}σ");
    }

    #[test]
    fn pinned_unicode_version() {
        assert_eq!(unicode::lowercase("İKẞ"), "i\u{307}kß");
        assert_eq!(unicode::lowercase("caféAİ"), "caféai\u{307}");
        // These uppercase mappings were introduced after Unicode 15.
        assert_eq!(
            unicode::lowercase("\u{1c89}\u{a7cb}\u{10d50}"),
            "\u{1c89}\u{a7cb}\u{10d50}"
        );
    }
}
