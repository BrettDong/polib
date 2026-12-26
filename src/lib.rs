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

#![warn(missing_docs)]

pub mod catalog;
pub mod message;
pub mod metadata;
pub mod mo_file;
mod plural;
pub mod po_file;
