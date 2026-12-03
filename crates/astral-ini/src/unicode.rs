use crate::unicode_data::{CASE_IGNORABLE, CASED, LOWERCASE};

/// Lowercase with CPython 3.12's Unicode tables, including contextual final sigma.
pub(crate) fn lowercase(source: &str) -> String {
    if source.is_ascii() {
        return source.to_ascii_lowercase();
    }
    let mut result = String::with_capacity(source.len());
    let mut preceding_cased = false;
    for (index, character) in source.char_indices() {
        if character.is_ascii() {
            result.push(character.to_ascii_lowercase());
        } else if character == '\u{130}' {
            result.push_str("i\u{307}");
        } else if character == '\u{3a3}' {
            let following_cased = source[index + character.len_utf8()..]
                .chars()
                .find(|&c| !contains(CASE_IGNORABLE, c))
                .is_some_and(|c| contains(CASED, c));
            result.push(if preceding_cased && !following_cased {
                '\u{3c2}'
            } else {
                '\u{3c3}'
            });
        } else {
            result.push(lowercase_character(character));
        }
        if !contains(CASE_IGNORABLE, character) {
            preceding_cased = contains(CASED, character);
        }
    }
    result
}

/// Apply a single-character mapping. The caller handles expansion and final sigma.
fn lowercase_character(character: char) -> char {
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
    use crate::unicode;

    #[test]
    fn contextual_sigma() {
        assert_eq!(unicode::lowercase("ΟΣ"), "ος");
        assert_eq!(unicode::lowercase("ΟΣΑ"), "οσα");
        assert_eq!(unicode::lowercase("ΟΣ'"), "ος'");
        assert_eq!(unicode::lowercase("ΟΣ'Α"), "οσ'α");
        assert_eq!(unicode::lowercase("Ο\u{301}Σ\u{301}"), "ο\u{301}ς\u{301}");
        assert_eq!(unicode::lowercase("\u{345}Σ"), "\u{345}σ");
    }

    #[test]
    fn pinned_unicode_version() {
        assert_eq!(unicode::lowercase("İKẞ"), "i\u{307}kß");
        // These uppercase mappings were introduced after Unicode 15.
        assert_eq!(
            unicode::lowercase("\u{1c89}\u{a7cb}\u{10d50}"),
            "\u{1c89}\u{a7cb}\u{10d50}"
        );
    }
}
