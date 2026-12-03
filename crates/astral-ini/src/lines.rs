use std::{iter, mem};

use crate::{Delimiters, Newlines};

/// Nonempty, non-comment lines with their original positions in the input.
pub(crate) struct Lines<'input> {
    remaining: &'input str,
    newlines: Newlines,
    number: usize,
}

impl<'input> Lines<'input> {
    pub(crate) fn new(input: &'input str, newlines: Newlines) -> Self {
        Self {
            remaining: input,
            newlines,
            number: 0,
        }
    }

    // Avoid a separate call for every skipped comment or blank line.
    #[inline(always)]
    fn next_raw(&mut self) -> Option<&'input str> {
        if self.remaining.is_empty() {
            return None;
        }
        let bytes = self.remaining.as_bytes();
        let end = match self.newlines {
            Newlines::LfOrCrLf => memchr::memchr(b'\n', bytes),
            Newlines::Universal => memchr::memchr2(b'\r', b'\n', bytes),
        };
        let Some(end) = end else {
            return Some(mem::take(&mut self.remaining));
        };
        let line = &self.remaining[..end];
        // In LF mode a preceding CR is trimmed as trailing whitespace.
        let crlf = self.newlines == Newlines::Universal && bytes[end..].starts_with(b"\r\n");
        self.remaining = &self.remaining[end + 1 + usize::from(crlf)..];
        Some(line)
    }
}

impl<'input> Iterator for Lines<'input> {
    type Item = Line<'input>;

    // Keep the line fields in the parse loop. Returning them through the stack
    // slows down short options in builds without link-time optimization.
    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        let mut blanks = 0;
        while let Some(raw) = self.next_raw() {
            self.number += 1;
            // Python counts indentation in characters, including one per tab.
            let mut chars = raw.char_indices().enumerate();
            let Some((indent, (start, first))) = chars.find(|&(_, (_, c))| !is_whitespace(c))
            else {
                blanks += 1;
                continue;
            };
            if matches!(first, '#' | ';') {
                continue;
            }
            return Some(Line {
                number: self.number,
                text: &raw[start..],
                indent,
                blanks,
            });
        }
        None
    }
}

pub(crate) struct Line<'input> {
    pub(crate) number: usize,
    pub(crate) indent: usize,
    text: &'input str,
    blanks: usize,
}

impl<'input> Line<'input> {
    #[inline]
    pub(crate) fn section_name(&self) -> Option<&'input str> {
        let (name, _) = self.text.strip_prefix('[')?.rsplit_once(']')?;
        (!name.is_empty()).then_some(name)
    }

    #[inline]
    pub(crate) fn split_option(
        &self,
        delimiters: Delimiters,
    ) -> Option<(&'input str, &'input str)> {
        let bytes = self.text.as_bytes();
        let delimiter = match delimiters {
            Delimiters::Equals => memchr::memchr(b'=', bytes),
            Delimiters::EqualsAndColon => memchr::memchr2(b'=', b':', bytes),
        }?;
        let name = self.text[..delimiter].trim_end_matches(is_whitespace);
        let value = self.text[delimiter + 1..].trim_matches(is_whitespace);
        Some((name, value))
    }

    /// Blank lines are significant only when followed by a continuation.
    pub(crate) fn append_to(&self, value: &mut String) {
        let text = self.text.trim_end_matches(is_whitespace);
        value.reserve(self.blanks + 1 + text.len());
        value.extend(iter::repeat_n('\n', self.blanks + 1));
        value.push_str(text);
    }
}

/// Python's `str.isspace()` also includes the ASCII information separators.
fn is_whitespace(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}
