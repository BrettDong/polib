//! A library for reading, manipulating, and writing GNU gettext translation data.
//!
//! It supports parsing and writing `.po` files and writing `.mo` files. Only UTF-8 encoded input
//! is supported.
//!
//! A [`Message`](message::Message) is one translation entry. [`MessageKey`](message::MessageKey)
//! identifies messages in a [`Catalog`](catalog::Catalog), which holds them in insertion order
//! alongside [`CatalogMetadata`](metadata::CatalogMetadata) parsed from the PO header.
//!
//! # Example
//!
//! ```
//! use polib::catalog::Catalog;
//! use polib::message::Message;
//! use polib::metadata::CatalogMetadata;
//!
//! let mut catalog = Catalog::new(CatalogMetadata::default());
//! catalog.append_or_update(
//!     Message::build_singular()
//!         .with_msgid("Hello")
//!         .with_msgstr("Hallo")
//!         .build(),
//! );
//!
//! for message in catalog.messages() {
//!     println!("{} => {}", message.msgid(), message.msgstr().unwrap_or(""));
//! }
//! ```
//!
//! # Ownership and catalog attachment
//!
//! A [`Message`](message::Message) is an owned value. Builders and
//! [`Catalog::detach_message`](catalog::Catalog::detach_message) produce detached messages;
//! [`Catalog::append_or_update`](catalog::Catalog::append_or_update) transfers ownership into a
//! [`Catalog`](catalog::Catalog).
//!
//! Once attached, a message is accessed through borrowed references or a temporary
//! [`MessageMut`](catalog::MessageMut) view. Key changes go through
//! [`Catalog::rekey_message`](catalog::Catalog::rekey_message); detaching transfers ownership
//! back to the caller, while deleting drops the message.
//!
//! # Migrating from 0.3
//!
//! ## Message access and mutation
//!
//! | 0.3 API | Replacement |
//! | --- | --- |
//! | `MessageView`, `MessageMutView`, `CatalogMessageMutView`, `MessageMutProxy` | Inherent methods on [`Message`](message::Message) and [`MessageMut`](catalog::MessageMut) |
//! | `MessageMutProxy::delete` / `detach` | [`Catalog::delete_message`](catalog::Catalog::delete_message) / [`Catalog::detach_message`](catalog::Catalog::detach_message) with a key |
//! | `msgstr()`, `msgstr_plural()`, `msgid_plural()` returning `Result` | Return `Option`; `SingularPluralMismatchError` was removed |
//! | `set_msgstr(value)` | `if let Some(msgstr) = message.msgstr_mut() { *msgstr = value }` |
//! | `set_msgctxt` / `set_msgid` / `set_msgid_plural` | [`Catalog::rekey_message`](catalog::Catalog::rekey_message) or [`Message::rekey`](message::Message::rekey) |
//!
//! ## Catalog and builders
//!
//! | 0.3 API | Replacement |
//! | --- | --- |
//! | `Catalog` lookup, deletion, and detachment taking `(msgctxt, msgid, msgid_plural)` | Methods take `&MessageKey`; construct with [`MessageKey::new`](message::MessageKey::new) or a helper |
//! | `MessageBuilder`, `.done()`, and `&mut self` builder methods | [`Message::build_singular`](message::Message::build_singular) / [`Message::build_plural`](message::Message::build_plural); methods consume `self` and finish with `.build()` |
//!
//! ## Errors and serialization
//!
//! | 0.3 API | Replacement |
//! | --- | --- |
//! | Opaque/string parser and metadata errors | [`PoParseError`](po_file::PoParseError) with [`kind()`](po_file::PoParseError::kind), [`path()`](po_file::PoParseError::path), [`line()`](po_file::PoParseError::line), and [`column()`](po_file::PoParseError::column); [`PoParseErrorKind`](po_file::PoParseErrorKind); [`MetadataParseError`](metadata::MetadataParseError); and [`PluralRulesError`](metadata::PluralRulesError) |
//! | `POParseOptions`, `parse_with_option`, `parse_from_reader_with_option` | [`PoParseOptions`](po_file::PoParseOptions), [`po_file::parse_with_options`] and [`po_file::parse_from_reader_with_options`]; options are passed by value |
//! | [`po_file::write_sort_by`] comparator over `&&dyn MessageView` | Comparator over `(&Message, &Message)` |
//! | [`mo_file::compile_from_po`] returning `Box<dyn Error>` | Returns [`CompileError`](mo_file::CompileError) |
//! | `mo_file::write(catalog, path)` | [`mo_file::write_to_file`]; use [`mo_file::write`] for any `Write` |
//!
//! ## Behavior changes
//!
//! - Plural messages are translated only when they have at least one form and every form is
//!   non-empty; this also applies to `translated_only` PO parsing.
//! - Malformed quoted strings, orphaned content, and unrecognized non-empty lines now return a
//!   [`PoParseError`](po_file::PoParseError) instead of panicking or being ignored.
//! - [`Message`](message::Message) no longer implements `Default`; use
//!   [`Message::build_singular`](message::Message::build_singular) or
//!   [`Message::build_plural`](message::Message::build_plural) instead.
//! - [`PoParseError`](po_file::PoParseError) no longer implements `Clone`, `Eq`, or `PartialEq`
//!   because it wraps [`std::io::Error`].

#![warn(missing_docs)]

pub mod catalog;
pub mod message;
pub mod metadata;
pub mod mo_file;
mod plural;
pub mod po_file;
