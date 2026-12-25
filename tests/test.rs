use polib::catalog::{Catalog, RekeyError};
use polib::message::{Message, MessageKey, MessagePluralityMismatchError};
use polib::metadata::CatalogMetadata;
use polib::mo_file;
use polib::po_file::{self, POParseError};
use std::path::Path;

fn key(msgctxt: Option<&str>, msgid: &str, msgid_plural: Option<&str>) -> MessageKey {
    MessageKey::new(msgctxt, msgid, msgid_plural)
}

fn validate_catalog(catalog: &Catalog) {
    assert_eq!(catalog.count(), 4);
    for (index, message) in catalog.messages().enumerate() {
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
                    .map(|forms| forms[0].as_str())
                    .unwrap_or("None?"),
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
    }
}

fn validate_catalog_sort(catalog: &Catalog) {
    assert_eq!(catalog.count(), 4);
    for (index, message) in catalog.messages().enumerate() {
        if index == 0 {
            assert!(message.msgctxt().is_none());
            assert_eq!(message.msgid(), "Book");
            assert!(message.is_plural());
            assert!(message.is_translated());
            assert_eq!(message.msgid_plural().unwrap_or("None?"), "Books");
            assert_eq!(
                message
                    .msgstr_plural()
                    .map(|forms| forms[0].as_str())
                    .unwrap_or("None?"),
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
    }
}

fn feed_test_po() -> Vec<u8> {
    let path = Path::new("./tests/sample.po");
    let text = std::fs::read_to_string(path).unwrap();
    text.as_bytes().into()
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
        assert!(
            matches!(result, Err(POParseError::MalformedQuotedString)),
            "expected malformed quoted string error for input: {input:?}"
        );
    }

    let result = po_file::parse_from_reader(&b"msgid \"Hello\"\nmsgstr \"Hi\"\n\n"[..]);
    assert!(matches!(result, Err(POParseError::MissingMetadata)));
}

#[test]
fn po_round_trip_sort() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut writer = std::io::BufWriter::new(Vec::new());
    po_file::write_sort_by(&catalog, &mut writer, |a, b| a.source().cmp(b.source())).unwrap();
    let po_bytes = writer.into_inner().unwrap();
    let catalog_2 = po_file::parse_from_reader(&*po_bytes).unwrap();
    validate_catalog_sort(&catalog_2);
}

#[test]
fn mutate_message_content() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let messages: Vec<&mut Message> = catalog.messages_mut().collect();
    assert_eq!(messages.len(), 4);

    let message = catalog
        .find_message_mut(&key(None, "Untranslated", None))
        .unwrap();
    assert!(!message.is_translated());
    *message.msgstr_mut().unwrap() = "Now translated".to_string();
    assert!(message.is_translated());
    assert_eq!(message.msgstr(), Some("Now translated"));
}

#[test]
fn retain_and_retain_mut() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut filtered = 0;
    catalog.retain(|message| {
        let keep = message.is_translated() && !message.is_fuzzy();
        if !keep {
            filtered += 1;
        }
        keep
    });
    assert_eq!(filtered, 1);
    assert_eq!(catalog.count(), 3);
    assert!(catalog
        .find_message(&key(None, "Untranslated", None))
        .is_none());
    assert!(catalog.find_message(&key(None, "Hello", None)).is_some());

    catalog.retain_mut(|message| {
        if message.msgid() == "Hello" {
            *message.msgstr_mut().unwrap() = "Hi".to_string();
        }
        message.msgid() != "Book"
    });
    assert_eq!(catalog.count(), 2);
    assert_eq!(
        catalog
            .find_message(&key(None, "Hello", None))
            .unwrap()
            .msgstr(),
        Some("Hi")
    );
    assert!(catalog
        .find_message(&key(None, "Book", Some("Books")))
        .is_none());
}

#[test]
fn rekey_message_updates_index() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();

    catalog
        .rekey_message(
            &key(Some("Context"), "Good", None),
            key(Some("New Context"), "Great", None),
        )
        .unwrap();
    assert!(catalog
        .find_message(&key(Some("Context"), "Good", None))
        .is_none());
    let rekeyed = catalog
        .find_message(&key(Some("New Context"), "Great", None))
        .unwrap();
    assert_eq!(rekeyed.msgstr(), Some("\"\n\"123"));

    catalog
        .rekey_message(
            &key(None, "Book", Some("Books")),
            key(None, "Books", Some("Volumes")),
        )
        .unwrap();
    let rekeyed = catalog
        .find_message(&key(None, "Books", Some("Volumes")))
        .unwrap();
    assert_eq!(rekeyed.msgid_plural().unwrap(), "Volumes");

    assert_eq!(
        catalog.rekey_message(&key(None, "Missing", None), key(None, "Other", None)),
        Err(RekeyError::MessageNotFound)
    );
    assert_eq!(
        catalog.rekey_message(&key(None, "Hello", None), key(None, "Untranslated", None)),
        Err(RekeyError::DuplicateKey)
    );
    assert_eq!(
        catalog.rekey_message(
            &key(None, "Hello", None),
            key(None, "Hello", Some("Hellos"))
        ),
        Err(RekeyError::PluralityMismatch(MessagePluralityMismatchError))
    );
}

#[test]
fn delete_and_detach_message_keep_index_consistent() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();

    let detached = catalog.detach_message(&key(None, "Hello", None)).unwrap();
    assert_eq!(detached.msgid(), "Hello");
    assert!(catalog.find_message(&key(None, "Hello", None)).is_none());

    assert!(catalog.delete_message(&key(None, "Untranslated", None)));
    assert!(!catalog.delete_message(&key(None, "Untranslated", None)));
    assert!(catalog
        .find_message(&key(None, "Untranslated", None))
        .is_none());
    assert!(catalog
        .find_message(&key(None, "Book", Some("Books")))
        .is_some());
}

#[test]
fn rekey_detached_message() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();

    let detached = catalog
        .detach_message(&key(None, "Book", Some("Books")))
        .unwrap();
    let rekeyed = detached.rekey(key(None, "Books", Some("Volumes"))).unwrap();
    assert_eq!(rekeyed.msgid(), "Books");
    assert_eq!(rekeyed.msgid_plural(), Some("Volumes"));

    catalog.append_or_update(rekeyed);
    assert!(catalog
        .find_message(&key(None, "Book", Some("Books")))
        .is_none());
    assert!(catalog
        .find_message(&key(None, "Books", Some("Volumes")))
        .is_some());

    let detached = catalog
        .detach_message(&key(None, "Untranslated", None))
        .unwrap();
    assert_eq!(
        detached.rekey(key(None, "Untranslated", Some("Untranslateds"))),
        Err(MessagePluralityMismatchError)
    );

    let detached = catalog.detach_message(&key(None, "Hello", None)).unwrap();
    let rekeyed = detached.rekey(key(Some(""), "Greeting", None)).unwrap();
    assert_eq!(rekeyed.msgctxt(), None);
    assert_eq!(rekeyed.msgid(), "Greeting");
}

#[test]
fn empty_context_is_normalized() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    assert!(catalog
        .find_message(&key(Some(""), "Hello", None))
        .is_some());
    let mut catalog = catalog;
    catalog
        .rekey_message(
            &key(Some(""), "Hello", None),
            key(Some(""), "Greeting", None),
        )
        .unwrap();
    assert!(catalog.find_message(&key(None, "Greeting", None)).is_some());
}

#[test]
fn lazy_delete_compacts_and_preserves_order() {
    let mut catalog = Catalog::new(CatalogMetadata::default());
    for i in 0..200 {
        let message = Message::build_singular()
            .with_msgid(format!("msg-{i:03}"))
            .with_msgstr(format!("str-{i:03}"))
            .build();
        catalog.append_or_update(message);
    }

    for i in (0..200).step_by(2) {
        assert!(catalog.delete_message(&key(None, &format!("msg-{i:03}"), None)));
    }

    assert_eq!(catalog.count(), 100);
    let remaining: Vec<String> = catalog
        .messages()
        .map(|message| message.msgid().to_string())
        .collect();
    let expected: Vec<String> = (0..200)
        .filter(|i| i % 2 == 1)
        .map(|i| format!("msg-{i:03}"))
        .collect();
    assert_eq!(remaining, expected);
    for i in (0..200).step_by(2) {
        assert!(catalog
            .find_message(&key(None, &format!("msg-{i:03}"), None))
            .is_none());
    }
    for i in (1..200).step_by(2) {
        assert_eq!(
            catalog
                .find_message(&key(None, &format!("msg-{i:03}"), None))
                .unwrap()
                .msgstr(),
            Some(format!("str-{i:03}").as_str())
        );
    }
}

#[test]
fn catalog_equality_clone_and_debug_ignore_tombstones() {
    let mut with_tombstone = Catalog::new(CatalogMetadata::default());
    let message0 = Message::build_singular()
        .with_msgid("first")
        .with_msgstr("one")
        .build();
    let message1 = Message::build_singular()
        .with_msgid("removed")
        .with_msgstr("gone")
        .build();
    let message2 = Message::build_singular()
        .with_msgid("second")
        .with_msgstr("two")
        .build();
    with_tombstone.append_or_update(message0.clone());
    with_tombstone.append_or_update(message1);
    with_tombstone.append_or_update(message2.clone());
    assert!(with_tombstone.delete_message(&key(None, "removed", None)));

    let mut compact = Catalog::new(CatalogMetadata::default());
    compact.append_or_update(message0);
    compact.append_or_update(message2);

    assert_eq!(with_tombstone, compact);
    assert_eq!(with_tombstone.clone(), compact);
    assert_eq!(format!("{with_tombstone:?}"), format!("{compact:?}"));
    assert_eq!(with_tombstone.clone().count(), 2);
    assert_eq!(
        with_tombstone.clone().messages().count(),
        compact.messages().count()
    );

    let mut reversed = Catalog::new(CatalogMetadata::default());
    reversed.append_or_update(
        Message::build_singular()
            .with_msgid("second")
            .with_msgstr("two")
            .build(),
    );
    reversed.append_or_update(
        Message::build_singular()
            .with_msgid("first")
            .with_msgstr("one")
            .build(),
    );
    assert_ne!(compact, reversed);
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
fn mo_write_to_writer_and_typed_compile_error() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut output = Vec::new();
    mo_file::write_to_writer(&catalog, &mut output).unwrap();
    assert!(output.starts_with(&0x950412deu32.to_ne_bytes()));

    let missing = Path::new("./tests/does-not-exist.po");
    let error = mo_file::compile_from_po(missing, Path::new("./tests/out.mo")).unwrap_err();
    assert!(matches!(
        error,
        mo_file::CompileError::Parse(POParseError::Io(_))
    ));
}
