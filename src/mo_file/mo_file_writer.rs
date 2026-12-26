//! Write MO files.

use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
};

use crate::{catalog::Catalog, message::Message};

fn original_repr_len(message: &Message) -> usize {
    let mut result = 0usize;
    if let Some(ctxt) = message.msgctxt() {
        result += ctxt.len() + 1;
    }
    result += message.msgid().len();
    if message.is_plural() {
        result += 1 + message.msgid_plural().unwrap().len();
    }
    result
}

fn write_original_repr<W: Write + ?Sized>(writer: &mut W, message: &Message) -> io::Result<()> {
    if let Some(ctxt) = message.msgctxt() {
        writer.write_all(ctxt.as_bytes())?;
        writer.write_all(&[4u8])?;
    }
    writer.write_all(message.msgid().as_bytes())?;
    if message.is_plural() {
        writer.write_all(&[0u8])?;
        writer.write_all(message.msgid_plural().unwrap().as_bytes())?;
    }
    Ok(())
}

fn translated_repr_len(message: &Message) -> usize {
    if message.is_singular() {
        message.msgstr().unwrap().len()
    } else {
        let forms = message.msgstr_plural().unwrap();
        forms.iter().map(String::len).sum::<usize>() + forms.len().saturating_sub(1)
    }
}

fn write_translated_repr<W: Write + ?Sized>(writer: &mut W, message: &Message) -> io::Result<()> {
    if message.is_singular() {
        writer.write_all(message.msgstr().unwrap().as_bytes())?;
    } else {
        writer.write_all(message.msgstr_plural().unwrap().join("\u{0000}").as_bytes())?;
    }
    Ok(())
}

/// Write `catalog` as binary MO data to `writer`.
///
/// Messages are written in canonical key order as required by the MO format.
///
/// # Errors
///
/// Returns an error if writing to `writer` fails.
pub fn write<W: Write + ?Sized>(catalog: &Catalog, writer: &mut W) -> io::Result<()> {
    let metadata = catalog.metadata.export_for_mo();

    // Header
    let magic_number: u32 = 0x950412de;
    let format_ver: u32 = 0x00000000;
    let num_strings = catalog.count() + 1;
    let orig_table_offset = 28;
    let trans_table_offset = orig_table_offset + 8 * num_strings;
    writer.write_all(&magic_number.to_ne_bytes())?;
    writer.write_all(&format_ver.to_ne_bytes())?;
    writer.write_all(&(num_strings as u32).to_ne_bytes())?;
    writer.write_all(&(orig_table_offset as u32).to_ne_bytes())?;
    writer.write_all(&(trans_table_offset as u32).to_ne_bytes())?;
    writer.write_all(&[0u8; 4])?;
    writer.write_all(&[0u8; 4])?;

    // O table
    let mut offset = trans_table_offset + 8 * num_strings;
    writer.write_all(&0u32.to_ne_bytes())?;
    writer.write_all(&(offset as u32).to_ne_bytes())?;
    offset += 1;
    for message in catalog.messages_by_key() {
        let length = original_repr_len(message);
        writer.write_all(&(length as u32).to_ne_bytes())?;
        writer.write_all(&(offset as u32).to_ne_bytes())?;
        offset += length + 1;
    }

    // T table
    writer.write_all(&(metadata.len() as u32).to_ne_bytes())?;
    writer.write_all(&(offset as u32).to_ne_bytes())?;
    offset += metadata.len() + 1;
    for message in catalog.messages_by_key() {
        let length = translated_repr_len(message);
        writer.write_all(&(length as u32).to_ne_bytes())?;
        writer.write_all(&(offset as u32).to_ne_bytes())?;
        offset += length + 1;
    }

    // O strings
    writer.write_all(&[0u8])?;
    for message in catalog.messages_by_key() {
        write_original_repr(writer, message)?;
        writer.write_all(&[0u8])?;
    }

    // T strings
    writer.write_all(metadata.as_bytes())?;
    writer.write_all(&[0u8])?;
    for message in catalog.messages_by_key() {
        write_translated_repr(writer, message)?;
        writer.write_all(&[0u8])?;
    }

    writer.flush()?;
    Ok(())
}

/// Write `catalog` as a binary MO file at `path`, creating or truncating the file.
///
/// # Errors
///
/// Returns an error if the file cannot be created or written.
pub fn write_to_file(catalog: &Catalog, path: &Path) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    write(catalog, &mut writer)
}
