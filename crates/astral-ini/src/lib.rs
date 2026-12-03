//! Read-only INI parsing for Python packaging.
//!
//! Parsing follows CPython 3.12's `ConfigParser(interpolation=None).read_string`.
//! Duplicate sections and options are errors, option names are lowercased using
//! Unicode 15, and `DEFAULT` options are inherited. Use [`Options`] for
//! case-sensitive names, `=`-only delimiters, and universal newlines.
//!
//! ```
//! use astral_ini::{Delimiters, Options};
//!
//! let ini = Options::default()
//!     .case_sensitive(true)
//!     .delimiters(Delimiters::Equals)
//!     .parse("[console_scripts]\nhello = example:main\n")?;
//! assert_eq!(ini.get("console_scripts", "hello"), Some("example:main"));
//! # Ok::<(), astral_ini::Error>(())
//! ```

mod error;
mod ini;
mod unicode;
mod unicode_data;

pub use error::{Error, ErrorKind};
pub use ini::{Delimiters, Ini, Options, Section};
