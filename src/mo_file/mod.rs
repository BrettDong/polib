//! Writing GNU gettext `.mo` files and compiling `.po` files to `.mo`.
//!
//! Use [`compile_from_po`] to convert a PO file directly:
//!
//! ```no_run
//! use polib::mo_file;
//! use std::path::Path;
//!
//! mo_file::compile_from_po(Path::new("messages.po"), Path::new("messages.mo")).unwrap();
//! ```
//!
//! Use [`write()`] to write MO data to any [`std::io::Write`] implementation, or
//! [`write_to_file()`] to write to a file path.

mod mo_file_writer;

pub use mo_file_writer::{write, write_to_file};

use crate::po_file::{self, PoParseError, PoParseOptions};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};

/// Error returned when compiling a PO file to MO format.
#[non_exhaustive]
#[derive(Debug)]
pub enum CompileError {
    /// The input PO file could not be parsed.
    Parse(PoParseError),
    /// The output MO file could not be written.
    Io {
        /// The underlying I/O error.
        source: std::io::Error,
        /// The output path, when known.
        path: Option<PathBuf>,
    },
}

impl From<PoParseError> for CompileError {
    fn from(error: PoParseError) -> Self {
        Self::Parse(error)
    }
}

impl From<std::io::Error> for CompileError {
    fn from(error: std::io::Error) -> Self {
        Self::Io {
            source: error,
            path: None,
        }
    }
}

impl Display for CompileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(error) => write!(f, "MO compile error: {error}"),
            Self::Io { source, path } => match path {
                Some(path) => write!(f, "MO compile error in {}: {source}", path.display()),
                None => write!(f, "MO compile error: {source}"),
            },
        }
    }
}

impl Error for CompileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Io { source, .. } => Some(source),
        }
    }
}

/// Compile a `.po` file to a `.mo` file.
///
/// Untranslated messages are skipped.
///
/// # Errors
///
/// Returns [`CompileError`] if parsing the input or writing the output fails.
pub fn compile_from_po(input_path: &Path, output_path: &Path) -> Result<(), CompileError> {
    let parse_options = PoParseOptions {
        message_body_only: true,
        translated_only: true,
    };
    let catalog = po_file::parse_with_options(input_path, parse_options)?;
    write_to_file(&catalog, output_path).map_err(|source| CompileError::Io {
        source,
        path: Some(output_path.to_path_buf()),
    })?;
    Ok(())
}
