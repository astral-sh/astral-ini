use std::fmt;

/// The reason an INI document could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// An option or other non-comment content occurred before any section.
    MissingSection,
    /// A named section appeared more than once.
    DuplicateSection,
    /// An option appeared more than once in the same section after case normalization.
    DuplicateOption,
    /// A line was neither a section, an option with a name and value delimiter, nor a continuation.
    InvalidLine,
}

/// A parsing failure and its one-based input line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    line: usize,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, line: usize) -> Self {
        Self { kind, line }
    }

    /// Return the reason parsing failed.
    pub const fn kind(self) -> ErrorKind {
        self.kind
    }

    /// Return the one-based line where the error was detected.
    pub const fn line(self) -> usize {
        self.line
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self.kind {
            ErrorKind::MissingSection => "expected a section header",
            ErrorKind::DuplicateSection => "duplicate section",
            ErrorKind::DuplicateOption => "duplicate option",
            ErrorKind::InvalidLine => "invalid option or section header",
        };
        write!(f, "{reason} at line {}", self.line)
    }
}

impl std::error::Error for Error {}
