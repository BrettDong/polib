//! Parse GNU gettext `.po` files.

use super::escape::{unescape, UnescapeError};
use crate::catalog::Catalog;
use crate::message::*;
use crate::metadata::{CatalogMetadata, MetadataParseError};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::str::{FromStr, Utf8Error};

/// PO file parse options.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct PoParseOptions {
    /// If true, parse only message fields and skip comments, source references, and flags.
    pub message_body_only: bool,
    /// If true, skip untranslated messages.
    pub translated_only: bool,
}

impl PoParseOptions {
    /// Create default parse options.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Error returned when parsing a PO file, with optional path and source location context.
#[derive(Debug)]
#[non_exhaustive]
pub struct PoParseError {
    kind: PoParseErrorKind,
    path: Option<PathBuf>,
    line: Option<usize>,
    column: Option<usize>,
}

/// The kind of a [`PoParseError`].
#[derive(Debug)]
#[non_exhaustive]
pub enum PoParseErrorKind {
    /// An I/O error occurred while reading the input.
    Io(std::io::Error),
    /// The input contained invalid UTF-8.
    Utf8(std::str::Utf8Error),
    /// The catalog metadata could not be parsed.
    Metadata(MetadataParseError),
    /// A string contained an invalid escape sequence.
    InvalidEscape(UnescapeError),
    /// A quoted string was malformed.
    MalformedQuotedString,
    /// The input did not start with a catalog metadata header.
    MissingMetadata,
    /// A continuation line appeared without a preceding message field.
    OrphanedContent,
    /// A non-empty line did not match any recognized PO syntax.
    UnrecognizedLine,
}

impl PoParseError {
    pub(crate) fn new(kind: PoParseErrorKind) -> Self {
        Self {
            kind,
            path: None,
            line: None,
            column: None,
        }
    }

    /// Get the underlying parse error kind.
    pub fn kind(&self) -> &PoParseErrorKind {
        &self.kind
    }

    /// Get the path of the parsed file, if this error came from a path-based parser.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Get the 1-based line number of the error, if available.
    pub fn line(&self) -> Option<usize> {
        self.line
    }

    /// Get the 1-based column number of the error, if available.
    pub fn column(&self) -> Option<usize> {
        self.column
    }

    pub(crate) fn with_path(mut self, path: &Path) -> Self {
        self.path = Some(path.to_path_buf());
        self
    }

    pub(crate) fn with_location(mut self, line: usize, column: Option<usize>) -> Self {
        self.line = Some(line);
        self.column = column;
        self
    }
}

impl From<PoParseErrorKind> for PoParseError {
    fn from(kind: PoParseErrorKind) -> Self {
        Self::new(kind)
    }
}

impl From<std::io::Error> for PoParseError {
    fn from(value: std::io::Error) -> Self {
        Self::new(PoParseErrorKind::Io(value))
    }
}

impl From<MetadataParseError> for PoParseError {
    fn from(value: MetadataParseError) -> Self {
        Self::new(PoParseErrorKind::Metadata(value))
    }
}

impl From<UnescapeError> for PoParseError {
    fn from(value: UnescapeError) -> Self {
        Self::new(PoParseErrorKind::InvalidEscape(value))
    }
}

impl From<Utf8Error> for PoParseError {
    fn from(value: Utf8Error) -> Self {
        Self::new(PoParseErrorKind::Utf8(value))
    }
}

impl std::fmt::Display for PoParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "PO parse error")?;
        if let Some(path) = &self.path {
            write!(f, " in {}", path.display())?;
        }
        if let Some(line) = self.line {
            write!(f, " at line {line}")?;
        }
        if let Some(column) = self.column {
            write!(f, ", column {column}")?;
        }
        write!(f, ": ")?;
        match &self.kind {
            PoParseErrorKind::Io(error) => write!(f, "I/O error: {error}"),
            PoParseErrorKind::Utf8(error) => write!(f, "invalid UTF-8: {error}"),
            PoParseErrorKind::Metadata(error) => write!(f, "{error}"),
            PoParseErrorKind::InvalidEscape(error) => write!(f, "{error}"),
            PoParseErrorKind::MalformedQuotedString => write!(f, "malformed quoted string"),
            PoParseErrorKind::MissingMetadata => {
                write!(f, "metadata does not exist or is ill-formed")
            }
            PoParseErrorKind::OrphanedContent => write!(f, "orphaned content"),
            PoParseErrorKind::UnrecognizedLine => write!(f, "unrecognized line"),
        }
    }
}

impl std::error::Error for PoParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            PoParseErrorKind::Io(error) => Some(error),
            PoParseErrorKind::Utf8(error) => Some(error),
            PoParseErrorKind::Metadata(error) => Some(error),
            PoParseErrorKind::InvalidEscape(error) => Some(error),
            PoParseErrorKind::MalformedQuotedString
            | PoParseErrorKind::MissingMetadata
            | PoParseErrorKind::OrphanedContent
            | PoParseErrorKind::UnrecognizedLine => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PoMessageField {
    None,
    TranslatorComments,
    ExtractedComments,
    Source,
    Flags,
    Context,
    ID,
    IDPlural,
    Translated,
    TranslatedPlural(usize),
}

#[derive(Default, Debug)]
struct PoMessage {
    translator_comments: String,
    extracted_comments: String,
    source: String,
    flags: String,
    msgctxt: String,
    msgid: String,
    msgid_plural: String,
    msgstr: String,
    msgstr_plural: Vec<String>,
}

struct PoParserState {
    line: usize,
    dirty: bool,
    metadata_parsed: bool,
    options: PoParseOptions,
    current_message: PoMessage,
    current_field: PoMessageField,
    field_locations: Vec<(PoMessageField, usize, usize)>,
    catalog: Catalog,
}

impl PoMessage {
    pub fn is_plural(&self) -> bool {
        !self.msgid_plural.is_empty()
    }

    pub fn is_translated(&self) -> bool {
        if self.is_plural() {
            !self.msgstr_plural.is_empty() && self.msgstr_plural.iter().all(|form| !form.is_empty())
        } else {
            !self.msgstr.is_empty()
        }
    }
}

impl Default for PoParserState {
    fn default() -> Self {
        Self::new(PoParseOptions::new())
    }
}

impl PoParserState {
    pub fn new(options: PoParseOptions) -> Self {
        PoParserState {
            line: 0,
            dirty: false,
            metadata_parsed: false,
            options,
            current_message: PoMessage::default(),
            current_field: PoMessageField::None,
            field_locations: Vec::new(),
            catalog: Catalog::empty(),
        }
    }

    fn record_location(&mut self, field: PoMessageField, column: usize) {
        if !self
            .field_locations
            .iter()
            .any(|(seen, _, _)| *seen == field)
        {
            self.field_locations.push((field, self.line, column));
        }
    }

    fn field_location(&self, field: PoMessageField) -> Option<(usize, usize)> {
        self.field_locations
            .iter()
            .find_map(|(seen, line, column)| (*seen == field).then_some((*line, *column)))
    }

    fn error_at_field(&self, error: PoParseError, field: PoMessageField) -> PoParseError {
        match self.field_location(field) {
            Some((line, column)) => error.with_location(line, Some(column)),
            None => error,
        }
    }

    fn unescape_field(&self, data: &str, field: PoMessageField) -> Result<String, PoParseError> {
        unescape(data).map_err(|error| self.error_at_field(PoParseError::from(error), field))
    }

    fn get_field(&mut self) -> Option<&mut String> {
        let message = &mut self.current_message;
        match self.current_field {
            PoMessageField::None => None,
            PoMessageField::TranslatorComments => Some(&mut message.translator_comments),
            PoMessageField::ExtractedComments => Some(&mut message.extracted_comments),
            PoMessageField::Source => Some(&mut message.source),
            PoMessageField::Flags => Some(&mut message.flags),
            PoMessageField::Context => Some(&mut message.msgctxt),
            PoMessageField::ID => Some(&mut message.msgid),
            PoMessageField::IDPlural => Some(&mut message.msgid_plural),
            PoMessageField::Translated => Some(&mut message.msgstr),
            PoMessageField::TranslatedPlural(idx) => {
                while message.msgstr_plural.len() <= idx {
                    message.msgstr_plural.push(String::new());
                }
                Some(&mut message.msgstr_plural[idx])
            }
        }
    }

    fn fill_field(&mut self, data: &str) -> Result<(), PoParseErrorKind> {
        let field = self.get_field().ok_or(PoParseErrorKind::OrphanedContent)?;
        field.push_str(data);
        Ok(())
    }

    fn fill_field_with_newline(&mut self, data: &str) -> Result<(), PoParseErrorKind> {
        let field = self.get_field().ok_or(PoParseErrorKind::OrphanedContent)?;
        if !field.is_empty() && !field.ends_with('\n') {
            field.push('\n');
        }
        field.push_str(data);
        Ok(())
    }

    fn strip_quotes(s: &str) -> Result<&str, PoParseErrorKind> {
        s.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or(PoParseErrorKind::MalformedQuotedString)
    }

    fn save_message(&mut self) -> Result<(), PoParseError> {
        let mut po_message = std::mem::take(&mut self.current_message);
        if !self.metadata_parsed {
            if po_message.msgid.is_empty() && !po_message.msgstr.is_empty() {
                if !po_message.translator_comments.is_empty() {
                    for line in po_message.translator_comments.split("\n") {
                        self.catalog.preheader.push(line.to_string());
                    }
                }
                let unescaped =
                    self.unescape_field(&po_message.msgstr, PoMessageField::Translated)?;
                let metadata = CatalogMetadata::parse(&unescaped).map_err(|error| {
                    self.error_at_field(PoParseError::from(error), PoMessageField::Translated)
                })?;
                self.catalog.metadata = metadata;
                self.metadata_parsed = true;
            } else {
                return Err(self.error_at_field(
                    PoParseError::from(PoParseErrorKind::MissingMetadata),
                    self.current_field,
                ));
            }
        } else if po_message.is_translated() || !self.options.translated_only {
            if po_message.is_plural() {
                for (index, plural_form) in po_message.msgstr_plural.iter_mut().enumerate() {
                    *plural_form =
                        self.unescape_field(plural_form, PoMessageField::TranslatedPlural(index))?;
                }
                let msgctxt = self.unescape_field(&po_message.msgctxt, PoMessageField::Context)?;
                let msgid = self.unescape_field(&po_message.msgid, PoMessageField::ID)?;
                let msgid_plural =
                    self.unescape_field(&po_message.msgid_plural, PoMessageField::IDPlural)?;
                self.catalog.append_or_update(
                    Message::build_plural()
                        .with_translator_comments(po_message.translator_comments)
                        .with_extracted_comments(po_message.extracted_comments)
                        .with_source(po_message.source)
                        .with_flags(MessageFlags::from_str(&po_message.flags).unwrap())
                        .with_msgctxt(msgctxt)
                        .with_msgid(msgid)
                        .with_msgid_plural(msgid_plural)
                        .with_msgstr_plural(po_message.msgstr_plural)
                        .build(),
                );
            } else {
                let msgctxt = self.unescape_field(&po_message.msgctxt, PoMessageField::Context)?;
                let msgid = self.unescape_field(&po_message.msgid, PoMessageField::ID)?;
                let msgstr = self.unescape_field(&po_message.msgstr, PoMessageField::Translated)?;
                self.catalog.append_or_update(
                    Message::build_singular()
                        .with_translator_comments(po_message.translator_comments)
                        .with_extracted_comments(po_message.extracted_comments)
                        .with_source(po_message.source)
                        .with_flags(MessageFlags::from_str(&po_message.flags).unwrap())
                        .with_msgctxt(msgctxt)
                        .with_msgid(msgid)
                        .with_msgstr(msgstr)
                        .build(),
                );
            }
        }
        self.field_locations.clear();
        self.current_field = PoMessageField::None;
        Ok(())
    }

    fn consume_line(&mut self, line: &str) -> Result<(), PoParseError> {
        static HEADER_FIELDS: [(&str, PoMessageField); 4] = [
            ("# ", PoMessageField::TranslatorComments),
            ("#. ", PoMessageField::ExtractedComments),
            ("#: ", PoMessageField::Source),
            ("#, ", PoMessageField::Flags),
        ];
        static CONTENT_FIELDS: [(&str, PoMessageField); 14] = [
            ("msgctxt ", PoMessageField::Context),
            ("msgid ", PoMessageField::ID),
            ("msgid_plural ", PoMessageField::IDPlural),
            ("msgstr ", PoMessageField::Translated),
            ("msgstr[0] ", PoMessageField::TranslatedPlural(0)),
            ("msgstr[1] ", PoMessageField::TranslatedPlural(1)),
            ("msgstr[2] ", PoMessageField::TranslatedPlural(2)),
            ("msgstr[3] ", PoMessageField::TranslatedPlural(3)),
            ("msgstr[4] ", PoMessageField::TranslatedPlural(4)),
            ("msgstr[5] ", PoMessageField::TranslatedPlural(5)),
            ("msgstr[6] ", PoMessageField::TranslatedPlural(6)),
            ("msgstr[7] ", PoMessageField::TranslatedPlural(7)),
            ("msgstr[8] ", PoMessageField::TranslatedPlural(8)),
            ("msgstr[9] ", PoMessageField::TranslatedPlural(9)),
        ];

        if line.is_empty() {
            if self.dirty {
                self.save_message()?;
                self.dirty = false;
            }
        } else if line.starts_with('#') {
            if !self.options.message_body_only {
                if line.len() > 1 {
                    for (prefix, field) in &HEADER_FIELDS {
                        if line.starts_with(*prefix) {
                            self.current_field = *field;
                            self.record_location(*field, prefix.len() + 1);
                            self.fill_field_with_newline(&line[prefix.len()..])
                                .map_err(|kind| {
                                    PoParseError::from(kind)
                                        .with_location(self.line, Some(prefix.len() + 1))
                                })?;
                            self.dirty = true;
                            break;
                        }
                    }
                } else {
                    // Empty translator comment that should be kept to respect
                    // the original file structure.
                    self.current_field = PoMessageField::TranslatorComments;
                    self.record_location(PoMessageField::TranslatorComments, 1);
                    self.fill_field_with_newline("").map_err(|kind| {
                        PoParseError::from(kind).with_location(self.line, Some(1))
                    })?;
                    self.dirty = true;
                }
            }
        } else if line.starts_with('m') {
            let mut matched = false;
            for (prefix, field) in &CONTENT_FIELDS {
                if line.starts_with(*prefix) {
                    matched = true;
                    self.current_field = *field;
                    let trimmed = &line[prefix.len()..];
                    let value = Self::strip_quotes(trimmed).map_err(|kind| {
                        PoParseError::from(kind).with_location(self.line, Some(prefix.len() + 1))
                    })?;
                    self.record_location(*field, prefix.len() + 1);
                    self.fill_field(value).map_err(|kind| {
                        PoParseError::from(kind).with_location(self.line, Some(prefix.len() + 1))
                    })?;
                    self.dirty = true;
                    break;
                }
            }
            if !matched {
                return Err(PoParseError::from(PoParseErrorKind::UnrecognizedLine)
                    .with_location(self.line, Some(1)));
            }
        } else if line.starts_with('"') {
            let value = Self::strip_quotes(line)
                .map_err(|kind| PoParseError::from(kind).with_location(self.line, Some(1)))?;
            self.fill_field(value)
                .map_err(|kind| PoParseError::from(kind).with_location(self.line, Some(1)))?;
            self.dirty = true;
        } else {
            return Err(PoParseError::from(PoParseErrorKind::UnrecognizedLine)
                .with_location(self.line, Some(1)));
        }

        Ok(())
    }
}

fn byte_offset_location(bytes: &[u8], offset: usize) -> (usize, usize) {
    let prefix = &bytes[..offset];
    let line = prefix.iter().filter(|&&byte| byte == b'\n').count() + 1;
    let line_start = prefix
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |index| index + 1);
    let column = String::from_utf8_lossy(&prefix[line_start..])
        .chars()
        .count()
        + 1;
    (line, column)
}

/// Parse a PO file from `read` using the given options.
///
/// # Errors
///
/// Returns [`PoParseError`] if reading fails, the input is not valid UTF-8, the metadata is
/// missing or invalid, or a quoted string or escape sequence is malformed.
pub fn parse_from_reader_with_options<R: Read>(
    read: R,
    options: PoParseOptions,
) -> Result<Catalog, PoParseError> {
    let mut read = read;
    let mut input = Vec::new();
    read.read_to_end(&mut input)?;
    let input = std::str::from_utf8(&input).map_err(|error| {
        let offset = error.valid_up_to();
        let (line, column) = byte_offset_location(&input, offset);
        PoParseError::from(error).with_location(line, Some(column))
    })?;
    let mut parser = PoParserState::new(options);
    for (line_number, line) in input.lines().enumerate() {
        parser.line = line_number + 1;
        parser.consume_line(line)?;
    }
    parser.line += 1;
    parser.consume_line("")?;
    Ok(parser.catalog)
}

/// Parse a PO file from `read` using default options.
///
/// # Errors
///
/// See [`parse_from_reader_with_options`].
pub fn parse_from_reader<R: Read>(read: R) -> Result<Catalog, PoParseError> {
    parse_from_reader_with_options(read, PoParseOptions::default())
}

/// Parse a PO file at `path` using the given options.
///
/// # Errors
///
/// Returns [`PoParseError`] if opening or reading fails, or if the file content is invalid (see
/// [`parse_from_reader_with_options`]).
pub fn parse_with_options(path: &Path, options: PoParseOptions) -> Result<Catalog, PoParseError> {
    let file =
        std::fs::File::open(path).map_err(|error| PoParseError::from(error).with_path(path))?;
    parse_from_reader_with_options(file, options).map_err(|error| error.with_path(path))
}

/// Parse a PO file at `path` using default options.
///
/// # Errors
///
/// See [`parse_with_options`].
pub fn parse(path: &Path) -> Result<Catalog, PoParseError> {
    parse_with_options(path, PoParseOptions::default())
}
