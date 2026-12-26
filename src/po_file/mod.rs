//! Parsing and writing GNU gettext `.po` files.
//!
//! ```
//! use polib::po_file;
//!
//! let input = r#"msgid ""
//! msgstr ""
//! "Content-Type: text/plain; charset=UTF-8\n"
//!
//! msgid "Hello"
//! msgstr "Hallo"
//! "#;
//! let mut catalog = po_file::parse_from_reader(input.as_bytes()).unwrap();
//! catalog.retain(|message| message.is_translated());
//!
//! let mut output = Vec::new();
//! po_file::write(&catalog, &mut output).unwrap();
//! assert!(std::str::from_utf8(&output).unwrap().contains("msgid \"Hello\""));
//! ```
//!
//! Use [`write_sort_by`] or [`write_to_file_sort_by`] to control message ordering.

mod escape;
mod po_file_parser;
mod po_file_writer;

pub use escape::UnescapeError;
pub use po_file_parser::{
    parse, parse_from_reader, parse_from_reader_with_options, parse_with_options,
};
pub use po_file_parser::{PoParseError, PoParseErrorKind, PoParseOptions};
pub use po_file_writer::{write, write_sort_by, write_to_file, write_to_file_sort_by};
