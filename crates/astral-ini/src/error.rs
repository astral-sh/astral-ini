use std::error;
use std::fmt::{self, Display, Formatter};

/// The reason an INI document could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// An option or other non-comment content occurred before any section.
    MissingSection,
    /// A `[DEFAULT]` header appeared when the parser was configured to reject it.
    ForbiddenDefaultSection,
    /// A named section appeared more than once.
    DuplicateSection,
    /// An option appeared more than once in the same section after case normalization.
    DuplicateOption,
    /// A line was neither a section, an option with a name and value delimiter, nor a continuation.
    InvalidLine,
}

/// A parsing failure and its one-based input line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct Error {
    kind: ErrorKind,
    line: usize,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, line: usize) -> Self {
        Self { kind, line }
    }

    /// Return the reason parsing failed.
    #[must_use]
    pub const fn kind(self) -> ErrorKind {
        self.kind
    }

    /// Return the one-based line where the error was detected.
    #[must_use]
    pub const fn line(self) -> usize {
        self.line
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let reason = match self.kind {
            ErrorKind::MissingSection => "expected a section header",
            ErrorKind::ForbiddenDefaultSection => "[DEFAULT] section is not allowed",
            ErrorKind::DuplicateSection => "duplicate section",
            ErrorKind::DuplicateOption => "duplicate option",
            ErrorKind::InvalidLine => "invalid option or section header",
        };
        write!(f, "{reason} at line {}", self.line)
    }
}

impl error::Error for Error {}
