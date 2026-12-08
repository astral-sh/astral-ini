//! Read-only INI parsing for Python packaging.
//!
//! Parsing follows CPython 3.12's `ConfigParser(interpolation=None).read_string`.
//! Duplicate sections and options are errors, option names are lowercased using
//! Unicode 15, and `DEFAULT` options are inherited. Use [`ParseOptions`] to
//! preserve option names, accept only `=` delimiters, enable universal
//! newlines, or reject `[DEFAULT]` headers.
//!
//! ```
//! use astral_ini::{Ini, ParseOptions};
//!
//! let input = "[console_scripts]\nHello = example:main\n";
//! let ini = Ini::parse_with(input, ParseOptions::ENTRY_POINTS)?;
//! assert_eq!(ini.get("console_scripts", "Hello"), Some("example:main"));
//! # Ok::<(), astral_ini::Error>(())
//! ```

mod error;
mod ini;
mod lines;
mod parse_options;
mod section;
mod unicode;
mod unicode_data;

pub use error::{Error, ErrorKind};
pub use ini::Ini;
pub use parse_options::{DefaultSection, Delimiters, Newlines, OptionNames, ParseOptions};
pub use section::{Section, SectionIter};
