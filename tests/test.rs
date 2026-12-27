use polib::catalog::Catalog;
use polib::message::Message;
use polib::mo_file;
use polib::po_file;
use std::path::Path;

fn validate_catalog(catalog: &Catalog) {
    assert_eq!(catalog.count(), 4);
    let mut index: usize = 0;
    for message in catalog.messages() {
        if index == 0 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Hello");
            assert!(message.is_singular());
            assert!(message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "Translated_Hello");
        } else if index == 1 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Book");
            assert!(message.is_plural());
            assert!(message.is_translated());
            assert_eq!(message.msgid_plural().unwrap_or("None?"), "Books");
            assert_eq!(
                message
                    .msgstr_plural()
                    .unwrap_or(&vec![String::from("None?")])[0],
                "Translated\n_\nBook"
            );
        } else if index == 2 {
            assert_eq!(message.msgctxt().unwrap_or("None?"), "Context");
            assert_eq!(message.msgid(), "Good");
            assert!(message.is_singular());
            assert!(message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "\"\n\"123");
        } else if index == 3 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Untranslated");
            assert!(!message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "");
        }

        index += 1;
    }
}

fn validate_catalog_sort(catalog: &Catalog) {
    assert_eq!(catalog.count(), 4);
    let mut index: usize = 0;
    for message in catalog.messages() {
        if index == 0 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Book");
            assert!(message.is_plural());
            assert!(message.is_translated());
            assert_eq!(message.msgid_plural().unwrap_or("None?"), "Books");
            assert_eq!(
                message
                    .msgstr_plural()
                    .unwrap_or(&vec![String::from("None?")])[0],
                "Translated\n_\nBook"
            );
        } else if index == 1 {
            assert_eq!(message.msgctxt().unwrap_or("None?"), "Context");
            assert_eq!(message.msgid(), "Good");
            assert!(message.is_singular());
            assert!(message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "\"\n\"123");
        } else if index == 2 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Hello");
            assert!(message.is_singular());
            assert!(message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "Translated_Hello");
        } else if index == 3 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Untranslated");
            assert!(!message.is_translated());
            assert_eq!(message.msgstr().unwrap_or("None?"), "");
        }

        index += 1;
    }
}

fn feed_test_po() -> Vec<u8> {
    let path = Path::new("./tests/sample.po");
    let text = std::fs::read_to_string(path).unwrap();
    return text.as_bytes().into();
}

#[test]
fn parse_sample_po() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    validate_catalog(&catalog);
}

#[test]
fn po_round_trip() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut writer = std::io::BufWriter::new(Vec::new());
    po_file::write(&catalog, &mut writer).unwrap();
    let po_bytes = writer.into_inner().unwrap();
    let catalog_2 = po_file::parse_from_reader(&*po_bytes).unwrap();
    validate_catalog(&catalog_2);
}

#[test]
fn parse_malformed_input_returns_error() {
    let inputs = ["msgid x\n", "msgstr \"\n", "\"\n", "msgid \"unterminated\n"];
    for input in inputs {
        let result = po_file::parse_from_reader(input.as_bytes());
        assert!(result.is_err(), "expected an error for input: {input:?}");
    }
}

#[test]
fn po_round_trip_sort() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut writer = std::io::BufWriter::new(Vec::new());
    po_file::write_sort_by(
        &catalog,
        &mut writer,
        Box::new(|a, b| a.source().cmp(b.source())),
    )
    .unwrap();
    let po_bytes = writer.into_inner().unwrap();
    let catalog_2 = po_file::parse_from_reader(&*po_bytes).unwrap();
    validate_catalog_sort(&catalog_2);
}

#[test]
fn parse_lf_crlf_and_mixed_line_endings() {
    let lf = "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \"Hello\"\nmsgstr \"World\"\n";
    let crlf = "msgid \"\"\r\nmsgstr \"\"\r\n\"Content-Type: text/plain; charset=UTF-8\\n\"\r\n\r\nmsgid \"Hello\"\r\nmsgstr \"World\"\r\n";
    let mixed = "msgid \"\"\r\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\r\n\nmsgid \"Hello\"\r\nmsgstr \"World\"\n";
    for (name, input) in [("lf", lf), ("crlf", crlf), ("mixed", mixed)] {
        let catalog = po_file::parse_from_reader(input.as_bytes())
            .unwrap_or_else(|error| panic!("{name} parse failed: {error}"));
        assert_eq!(catalog.count(), 1, "{name} count");
        let messages: Vec<_> = catalog.messages().collect();
        assert_eq!(messages[0].msgid(), "Hello", "{name} msgid");
        assert_eq!(messages[0].msgstr().unwrap(), "World", "{name} msgstr");
    }
}

#[test]
fn parse_line_longer_than_64_kib() {
    let long_msgid = "a".repeat(70_000);
    let input = format!(
        "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \"{long_msgid}\"\nmsgstr \"ok\"\n"
    );
    let catalog = po_file::parse_from_reader(input.as_bytes()).unwrap();
    assert_eq!(catalog.count(), 1);
    let messages: Vec<_> = catalog.messages().collect();
    assert_eq!(messages[0].msgid(), long_msgid);
}

#[test]
fn parse_invalid_utf8_returns_error() {
    let mut input =
        b"msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \""
            .to_vec();
    input.push(0xff);
    input.extend_from_slice(b"\"\nmsgstr \"bad\"\n");
    assert!(po_file::parse_from_reader(input.as_slice()).is_err());
}

#[test]
fn write_mo_with_empty_plural_forms() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let message = Message::build_plural()
        .with_msgid("book".to_string())
        .with_msgid_plural("books".to_string())
        .done();
    catalog.append_or_update(message);

    let path =
        std::env::temp_dir().join(format!("polib-mo-empty-plural-{}.mo", std::process::id()));
    mo_file::write(&catalog, &path).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() > 0);
    let _ = std::fs::remove_file(&path);
}
