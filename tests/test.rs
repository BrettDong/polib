use polib::catalog::{Catalog, RekeyError};
use polib::message::{Message, MessageKey};
use polib::metadata::CatalogMetadata;
use polib::mo_file;
use polib::po_file::{self, PoParseErrorKind};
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
        let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
        assert!(
            matches!(error.kind(), PoParseErrorKind::MalformedQuotedString),
            "expected malformed quoted string error for input: {input:?}"
        );
    }

    let error = po_file::parse_from_reader(&b"msgid \"Hello\"\nmsgstr \"Hi\"\n\n"[..]).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::MissingMetadata));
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
    let messages: Vec<_> = catalog.messages_mut().collect();
    assert_eq!(messages.len(), 4);

    let mut message = catalog
        .find_message_mut(&key(None, "Untranslated", None))
        .unwrap();
    assert!(!message.is_translated());
    *message.msgstr_mut().unwrap() = "Now translated".to_string();
    assert!(message.is_translated());
    assert_eq!(message.msgstr(), Some("Now translated"));
}

#[test]
fn mutate_message_mut_accessors() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    {
        let mut message = catalog
            .find_message_mut(&key(None, "Untranslated", None))
            .unwrap();
        message.translator_comments_mut().push_str("note");
        *message.extracted_comments_mut() = "dev".to_string();
        *message.source_mut() = "src/lib.rs:1".to_string();
        message.flags_mut().add_flag("fuzzy");
        assert!(message.is_fuzzy());
        *message.msgstr_mut().unwrap() = "Translated".to_string();
        assert!(message.is_translated());
        assert_eq!(message.msgstr(), Some("Translated"));
        assert!(message.msgstr_plural().is_none());
        assert!(message.msgstr_plural_mut().is_none());
    }
    let updated = catalog
        .find_message(&key(None, "Untranslated", None))
        .unwrap();
    assert_eq!(updated.translator_comments(), "note");
    assert_eq!(updated.extracted_comments(), "dev");
    assert_eq!(updated.source(), "src/lib.rs:1");

    {
        let mut message = catalog
            .find_message_mut(&key(None, "Book", Some("Books")))
            .unwrap();
        assert!(message.is_plural());
        assert!(message.msgstr().is_none());
        assert!(message.msgstr_mut().is_none());
        message
            .msgstr_plural_mut()
            .unwrap()
            .push("More".to_string());
        assert_eq!(
            message.msgstr_plural().unwrap().last().map(String::as_str),
            Some("More")
        );
    }
    assert_eq!(
        catalog
            .find_message(&key(None, "Book", Some("Books")))
            .unwrap()
            .msgstr_plural()
            .unwrap()
            .len(),
        2
    );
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
    assert!(matches!(
        catalog.rekey_message(
            &key(None, "Hello", None),
            key(None, "Hello", Some("Hellos"))
        ),
        Err(RekeyError::PluralityMismatch(_))
    ));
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
    let error = detached
        .rekey(key(None, "Untranslated", Some("Untranslateds")))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "message key plurality does not match message body"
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
    let error = po_file::parse_from_reader(input.as_slice()).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::Utf8(_)));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(error.line(), Some(5));
    assert_eq!(error.column(), Some(8));
}

#[test]
fn parse_invalid_escape_and_metadata_errors_preserve_sources() {
    let input =
        "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \"bad\"\nmsgstr \"\\q\"\n";
    let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::InvalidEscape(_)));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(error.line(), Some(6));
    assert_eq!(error.column(), Some(8));

    let input = "msgid \"\"\nmsgstr \"\"\n\"Plural-Forms: nplurals=0; plural=0;\\n\"\n";
    let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::Metadata(_)));
    let source = std::error::Error::source(&error).expect("metadata source");
    assert!(source.to_string().contains("nplurals equals to zero"));
}

#[test]
fn parse_orphaned_content_and_unrecognized_lines_return_error() {
    let error = po_file::parse_from_reader(&b"\"orphan\"\n"[..]).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::OrphanedContent));
    assert_eq!(error.line(), Some(1));
    assert_eq!(error.column(), Some(1));

    let input =
        "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nnonsense\n";
    let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::UnrecognizedLine));
    assert_eq!(error.line(), Some(5));
    assert_eq!(error.column(), Some(1));

    let input = "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid\"x\"\nmsgstr \"x\"\n";
    let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::UnrecognizedLine));
    assert_eq!(error.line(), Some(5));
}

#[test]
fn parse_lone_comment_marker_is_safe() {
    let input = "#\nmsgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n";
    let catalog = po_file::parse_from_reader(input.as_bytes()).unwrap();
    assert_eq!(catalog.count(), 0);
    assert_eq!(catalog.metadata.content_type, "text/plain; charset=UTF-8");

    let error = po_file::parse_from_reader(&b"#\n"[..]).unwrap_err();
    assert!(matches!(error.kind(), PoParseErrorKind::MissingMetadata));
}

#[test]
fn po_round_trip_empty_preheader_line() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    catalog.preheader.push(String::new());
    let mut output = Vec::new();
    po_file::write(&catalog, &mut output).unwrap();
    let reparsed = po_file::parse_from_reader(output.as_slice()).unwrap();
    assert_eq!(reparsed.count(), catalog.count());
}

#[test]
fn parse_errors_include_location_context() {
    let input = "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \"bad\nmsgstr \"x\"\n";
    let error = po_file::parse_from_reader(input.as_bytes()).unwrap_err();
    assert!(matches!(
        error.kind(),
        PoParseErrorKind::MalformedQuotedString
    ));
    assert_eq!(error.line(), Some(5));
    assert_eq!(error.column(), Some(7));
    assert!(error.path().is_none());

    let path = std::env::temp_dir().join(format!("polib-parse-error-{}.po", std::process::id()));
    std::fs::write(&path, "msgid \"broken\nmsgstr \"\"\n").unwrap();
    let error = po_file::parse(&path).unwrap_err();
    assert_eq!(error.path(), Some(path.as_path()));
    assert!(matches!(
        error.kind(),
        PoParseErrorKind::MalformedQuotedString
    ));
    assert_eq!(error.line(), Some(1));
    assert_eq!(error.column(), Some(7));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn write_mo_with_empty_plural_forms() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let message = Message::build_plural()
        .with_msgid("book".to_string())
        .with_msgid_plural("books".to_string())
        .build();
    catalog.append_or_update(message);

    let path =
        std::env::temp_dir().join(format!("polib-mo-empty-plural-{}.mo", std::process::id()));
    mo_file::write_to_file(&catalog, &path).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() > 0);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn mo_write_and_typed_compile_error() {
    let catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let mut output = Vec::new();
    mo_file::write(&catalog, &mut output).unwrap();
    assert!(output.starts_with(&0x950412deu32.to_ne_bytes()));

    let missing = Path::new("./tests/does-not-exist.po");
    let error = mo_file::compile_from_po(missing, Path::new("./tests/out.mo")).unwrap_err();
    match error {
        mo_file::CompileError::Parse(error) => {
            assert!(matches!(error.kind(), PoParseErrorKind::Io(_)));
            assert_eq!(error.path(), Some(missing));
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let output = std::env::temp_dir()
        .join(format!("polib-no-such-dir-{}", std::process::id()))
        .join("out.mo");
    let error = mo_file::compile_from_po(Path::new("./tests/sample.po"), &output).unwrap_err();
    match error {
        mo_file::CompileError::Io {
            path: Some(path), ..
        } => assert_eq!(path, output),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn retain_mut_panic_preserves_catalog_integrity() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        catalog.retain_mut(|message| {
            if message.msgid() == "Book" {
                panic!("intentional test panic");
            }
            if let Some(msgstr) = message.msgstr_mut() {
                *msgstr = "changed".to_string();
            }
            true
        });
    }));

    assert!(result.is_err());
    assert_eq!(catalog.count(), 4);
    assert_eq!(catalog.messages().count(), 4);
    for (ctxt, msgid, plural) in [
        (None, "Hello", None),
        (None, "Book", Some("Books")),
        (Some("Context"), "Good", None),
        (None, "Untranslated", None),
    ] {
        assert!(
            catalog.find_message(&key(ctxt, msgid, plural)).is_some(),
            "missing {msgid}"
        );
    }
    assert_eq!(
        catalog
            .find_message(&key(None, "Hello", None))
            .unwrap()
            .msgstr(),
        Some("changed")
    );
    assert!(catalog.delete_message(&key(None, "Untranslated", None)));
    assert_eq!(catalog.count(), 3);
}

#[test]
fn retain_and_retain_mut_with_tombstones() {
    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    assert!(catalog.delete_message(&key(None, "Untranslated", None)));
    catalog.retain(|message| message.msgid() != "Good");
    assert_eq!(catalog.count(), 2);
    let ids: Vec<_> = catalog
        .messages()
        .map(|message| message.msgid().to_string())
        .collect();
    assert_eq!(ids, ["Hello", "Book"]);
    assert!(catalog
        .find_message(&key(None, "Untranslated", None))
        .is_none());
    assert!(catalog
        .find_message(&key(Some("Context"), "Good", None))
        .is_none());
    assert!(catalog
        .find_message(&key(None, "Book", Some("Books")))
        .is_some());
    catalog.append_or_update(
        Message::build_singular()
            .with_msgid("New")
            .with_msgstr("new")
            .build(),
    );
    assert_eq!(catalog.count(), 3);
    assert!(catalog.find_message(&key(None, "New", None)).is_some());

    let mut catalog = po_file::parse_from_reader(&*feed_test_po()).unwrap();
    assert!(catalog.delete_message(&key(None, "Hello", None)));
    catalog.retain_mut(|message| {
        if message.msgid() == "Good" {
            *message.msgstr_mut().unwrap() = "Updated".to_string();
        }
        message.msgid() != "Untranslated"
    });
    assert_eq!(catalog.count(), 2);
    let ids: Vec<_> = catalog
        .messages()
        .map(|message| message.msgid().to_string())
        .collect();
    assert_eq!(ids, ["Book", "Good"]);
    assert_eq!(
        catalog
            .find_message(&key(Some("Context"), "Good", None))
            .unwrap()
            .msgstr(),
        Some("Updated")
    );
    assert!(catalog.find_message(&key(None, "Hello", None)).is_none());
    assert!(catalog
        .find_message(&key(None, "Untranslated", None))
        .is_none());
}

#[test]
fn iter_tracks_len_and_supports_double_ended_iteration() {
    let mut catalog = Catalog::new(CatalogMetadata::default());
    for i in 0..5 {
        catalog.append_or_update(
            Message::build_singular()
                .with_msgid(format!("m{i}"))
                .with_msgstr(format!("t{i}"))
                .build(),
        );
    }
    assert!(catalog.delete_message(&key(None, "m2", None)));

    let mut iter = catalog.messages();
    assert_eq!(iter.len(), 4);
    assert_eq!(iter.size_hint(), (4, Some(4)));
    assert_eq!(iter.next().unwrap().msgid(), "m0");
    assert_eq!(iter.next_back().unwrap().msgid(), "m4");
    assert_eq!(iter.len(), 2);
    assert_eq!(iter.next().unwrap().msgid(), "m1");
    assert_eq!(iter.next_back().unwrap().msgid(), "m3");
    assert_eq!(iter.len(), 0);
    assert!(iter.next().is_none());
    assert!(iter.next_back().is_none());

    let reversed: Vec<_> = catalog
        .messages()
        .rev()
        .map(|message| message.msgid().to_string())
        .collect();
    assert_eq!(reversed, ["m4", "m3", "m1", "m0"]);
}

#[test]
fn iter_mut_tracks_len_and_supports_double_ended_iteration() {
    let mut catalog = Catalog::new(CatalogMetadata::default());
    for i in 0..5 {
        catalog.append_or_update(
            Message::build_singular()
                .with_msgid(format!("m{i}"))
                .with_msgstr(format!("t{i}"))
                .build(),
        );
    }
    assert!(catalog.delete_message(&key(None, "m2", None)));

    let mut iter = catalog.messages_mut();
    assert_eq!(iter.len(), 4);
    {
        let mut first = iter.next().unwrap();
        assert_eq!(first.msgid(), "m0");
        *first.msgstr_mut().unwrap() = "first".to_string();
    }
    assert_eq!(iter.len(), 3);
    {
        let mut last = iter.next_back().unwrap();
        assert_eq!(last.msgid(), "m4");
        *last.msgstr_mut().unwrap() = "last".to_string();
    }
    assert_eq!(iter.len(), 2);
    let middle_ids: Vec<_> = iter
        .by_ref()
        .map(|message| message.msgid().to_string())
        .collect();
    assert_eq!(middle_ids, ["m1", "m3"]);
    assert!(iter.next().is_none());
    assert!(iter.next_back().is_none());

    let reversed: Vec<_> = catalog
        .messages_mut()
        .rev()
        .map(|message| message.msgid().to_string())
        .collect();
    assert_eq!(reversed, ["m4", "m3", "m1", "m0"]);
    assert_eq!(
        catalog
            .find_message(&key(None, "m0", None))
            .unwrap()
            .msgstr(),
        Some("first")
    );
    assert_eq!(
        catalog
            .find_message(&key(None, "m4", None))
            .unwrap()
            .msgstr(),
        Some("last")
    );
}

#[test]
fn translated_only_skips_plural_with_empty_form() {
    let input = "msgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\nmsgid \"book\"\nmsgid_plural \"books\"\nmsgstr[0] \"book\"\nmsgstr[1] \"\"\n";
    let options = po_file::PoParseOptions {
        message_body_only: true,
        translated_only: true,
    };
    let catalog = po_file::parse_from_reader_with_options(input.as_bytes(), options).unwrap();
    assert_eq!(catalog.count(), 0);

    let catalog = po_file::parse_from_reader(input.as_bytes()).unwrap();
    assert_eq!(catalog.count(), 1);
    assert!(!catalog.messages().next().unwrap().is_translated());
}

#[test]
fn plural_rule_errors_are_publicly_nameable() {
    use polib::metadata::{CatalogPluralRules, MetadataParseError, PluralRulesError};

    let error = CatalogPluralRules::parse("nplurals=x; plural=0;").unwrap_err();
    assert!(matches!(&error, PluralRulesError::InvalidNplurals { .. }));
    let metadata_error = MetadataParseError::from(error);
    assert!(matches!(metadata_error, MetadataParseError::PluralRules(_)));
}
