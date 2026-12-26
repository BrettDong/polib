//! Write PO files.

use super::escape::escape;
use crate::catalog::Catalog;
use crate::message::Message;
use std::cmp::Ordering;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

fn display_width(content: &str) -> usize {
    content.chars().count()
}

fn wrap(content: &str) -> Vec<&str> {
    let mut spaces: Vec<usize> = content.match_indices(' ').map(|m| m.0 + 1).collect();
    spaces.insert(0, 0);
    if *spaces.last().unwrap() < content.len() {
        spaces.push(content.len());
    }
    let mut spaces = spaces.iter().peekable();
    let mut result: Vec<&str> = Vec::new();
    let mut prev_width = 0;
    let mut prev_index = 0;
    let mut last_line_index = 0;
    while let Some(space) = spaces.next() {
        let begin = *space;
        let end = match spaces.peek() {
            Some(next_space) => **next_space,
            None => {
                break;
            }
        };
        let segment_width = display_width(&content[begin..end]);
        if prev_index == 0 || prev_width + segment_width <= 77 {
            prev_width += segment_width;
            prev_index = end;
        } else {
            result.push(&content[last_line_index..prev_index]);
            last_line_index = prev_index;
            prev_index = end;
            prev_width = segment_width;
        }
    }
    result.push(&content[last_line_index..]);
    result
}

/*
fn wrap(content: &str) -> Vec<String> {
    let mut splits = content.split_inclusive(' ');
    let mut result: Vec<String> = Vec::new();
    let mut current_line = String::new();
    let mut current_width = 0;
    while let Some(segment) = splits.next() {
        // println!("Segment = \"{}\"", segment);
        let segment_width = display_width(segment);
        // println!("Width = {} -> {}", current_width, current_width + segment_width);
        if current_width + segment_width <= 77 {
            current_width += segment_width;
            current_line.push_str(segment);
        } else {
            result.push(current_line);
            current_line = String::from(segment);
            current_width = segment_width;
        }
    }
    if !current_line.is_empty() {
        result.push(current_line);
    }
    result
}
*/

fn write_field<W: Write + ?Sized>(
    writer: &mut W,
    field_name: &str,
    content: &str,
) -> io::Result<()> {
    let escaped_content = escape(content);
    if content.match_indices('\n').count() <= 1
        && field_name.len() + display_width(escaped_content.as_str()) <= 78
    {
        writer.write_all(field_name.as_bytes())?;
        writer.write_all(b" \"")?;
        writer.write_all(escaped_content.as_bytes())?;
        writer.write_all(b"\"\n")?;
    } else {
        writer.write_all(field_name.as_bytes())?;
        writer.write_all(b" \"\"\n")?;
        let lines: Vec<&str> = escaped_content.split_inclusive("\\n").collect();
        for line in lines {
            let wrapped = wrap(line);
            for folded_line in wrapped {
                writer.write_all(b"\"")?;
                writer.write_all(folded_line.as_bytes())?;
                writer.write_all(b"\"\n")?;
            }
        }
    }
    Ok(())
}

fn write_internal<W: Write + ?Sized, F>(
    catalog: &Catalog,
    writer: &mut W,
    comparator: Option<F>,
) -> io::Result<()>
where
    F: FnMut(&Message, &Message) -> Ordering,
{
    if !catalog.preheader.is_empty() {
        for line in &catalog.preheader {
            if line.is_empty() {
                writer.write_all(b"#\n")?;
            } else {
                writer.write_all(b"# ")?;
                writer.write_all(line.as_bytes())?;
                writer.write_all(b"\n")?;
            }
        }
    }
    writer.write_all(b"msgid \"\"\n")?;
    write_field(writer, "msgstr", catalog.metadata.export_for_po().as_str())?;
    writer.write_all(b"\n")?;

    let mut messages = catalog.messages().collect::<Vec<&Message>>();
    if let Some(mut comparator) = comparator {
        messages.sort_by(|a, b| comparator(a, b));
    }

    for message in messages {
        if !message.translator_comments().is_empty() {
            for line in message.translator_comments().split('\n') {
                writer.write_all(b"# ")?;
                writer.write_all(line.as_bytes())?;
                writer.write_all(b"\n")?;
            }
        }
        if !message.extracted_comments().is_empty() {
            for line in message.extracted_comments().split('\n') {
                writer.write_all(b"#. ")?;
                writer.write_all(line.as_bytes())?;
                writer.write_all(b"\n")?;
            }
        }
        if !message.source().is_empty() {
            for line in message.source().split('\n') {
                writer.write_all(b"#: ")?;
                writer.write_all(line.as_bytes())?;
                writer.write_all(b"\n")?;
            }
        }
        if !message.flags().is_empty() {
            writer.write_all(b"#, ")?;
            writer.write_all(message.flags().to_string().as_bytes())?;
            writer.write_all(b"\n")?;
        }
        if let Some(ctxt) = message.msgctxt() {
            write_field(writer, "msgctxt", ctxt)?;
        }
        if message.is_singular() {
            write_field(writer, "msgid", message.msgid())?;
            write_field(writer, "msgstr", message.msgstr().unwrap())?;
        } else {
            write_field(writer, "msgid", message.msgid())?;
            write_field(writer, "msgid_plural", message.msgid_plural().unwrap())?;
            let plurals = message.msgstr_plural().unwrap();
            for (i, plural) in plurals.iter().enumerate() {
                write_field(writer, format!("msgstr[{}]", i).as_str(), plural.as_str())?;
            }
        }
        writer.write_all(b"\n")?;
    }
    writer.flush()?;
    Ok(())
}

/// Write `catalog` in PO format to `writer`.
///
/// # Errors
///
/// Returns an error if writing to `writer` fails.
pub fn write<W: Write + ?Sized>(catalog: &Catalog, writer: &mut W) -> io::Result<()> {
    write_internal(catalog, writer, None::<fn(&Message, &Message) -> Ordering>)
}

/// Write `catalog` in PO format to `path`, creating or truncating the file.
///
/// # Errors
///
/// Returns an error if the file cannot be created or written.
pub fn write_to_file(catalog: &Catalog, path: &Path) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    write_internal(
        catalog,
        &mut writer,
        None::<fn(&Message, &Message) -> Ordering>,
    )
}

/// Write `catalog` in PO format to `writer`, ordered by `comparator`.
///
/// # Errors
///
/// Returns an error if writing to `writer` fails.
pub fn write_sort_by<W: Write + ?Sized, F>(
    catalog: &Catalog,
    writer: &mut W,
    comparator: F,
) -> io::Result<()>
where
    F: FnMut(&Message, &Message) -> Ordering,
{
    write_internal(catalog, writer, Some(comparator))
}

/// Write `catalog` in PO format to `path`, ordered by `comparator`.
///
/// Creates or truncates the file.
///
/// # Errors
///
/// Returns an error if the file cannot be created or written.
pub fn write_to_file_sort_by<F>(catalog: &Catalog, path: &Path, comparator: F) -> io::Result<()>
where
    F: FnMut(&Message, &Message) -> Ordering,
{
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    write_internal(catalog, &mut writer, Some(comparator))
}
