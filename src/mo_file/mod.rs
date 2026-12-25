//! Writing to MO files.

mod mo_file_writer;

pub use mo_file_writer::{write, write_to_writer};

use crate::po_file::{self, POParseError, POParseOptions};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;

/// Error returned when compiling a PO file to MO format.
#[derive(Debug)]
pub enum CompileError {
    /// The input PO file could not be parsed.
    Parse(POParseError),
    /// The output MO file could not be written.
    Io(std::io::Error),
}

impl From<POParseError> for CompileError {
    fn from(error: POParseError) -> Self {
        Self::Parse(error)
    }
}

impl From<std::io::Error> for CompileError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl Display for CompileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(error) => write!(f, "MO compile error: {error}"),
            Self::Io(error) => write!(f, "MO compile error: {error}"),
        }
    }
}

impl Error for CompileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}

/// Compile a `.po` file to a `.mo` file.
pub fn compile_from_po(input_path: &Path, output_path: &Path) -> Result<(), CompileError> {
    let parse_options = POParseOptions {
        message_body_only: true,
        translated_only: true,
    };
    let catalog = po_file::parse_with_option(input_path, &parse_options)?;
    write(&catalog, output_path)?;
    Ok(())
}
