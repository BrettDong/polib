//! Messages, message keys, content, builders, and flags.
//!
//! Build singular and plural messages with [`Message::build_singular`] and
//! [`Message::build_plural`]:
//!
//! ```
//! use polib::message::Message;
//!
//! let singular = Message::build_singular()
//!     .with_msgid("Hello")
//!     .with_msgstr("Hallo")
//!     .build();
//!
//! let plural = Message::build_plural()
//!     .with_msgid("Book")
//!     .with_msgid_plural("Books")
//!     .with_msgstr_plural(vec!["Buch".into(), "Bücher".into()])
//!     .build();
//!
//! assert_eq!(singular.msgstr(), Some("Hallo"));
//! assert_eq!(plural.msgstr_plural().unwrap().len(), 2);
//! ```

mod accessors;
mod builder;
mod error;
mod flags;
mod key;

pub use builder::{PluralMessageBuilder, SingularMessageBuilder};
pub use error::MessagePluralityMismatchError;
pub use flags::MessageFlags;
pub use key::MessageKey;

/// Translation body of a [`Message`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MessageBody {
    /// Singular message translation.
    Singular {
        /// The translated string.
        msgstr: String,
    },
    /// Plural message translation.
    Plural {
        /// Translations for each plural form.
        msgstr_plural: Vec<String>,
    },
}

/// Key-independent payload of a message, shared with catalog mutable views.
///
/// This type is crate-private: callers mutate individual fields through [`Message`] and
/// [`MessageMut`](crate::catalog::MessageMut) accessors, so the [`MessageBody`] variant cannot be
/// replaced independently of the message key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MessageContent {
    /// Translator comments of the message.
    pub(crate) translator_comments: String,
    /// Developer comments of the message.
    pub(crate) extracted_comments: String,
    /// Source code location of the message.
    pub(crate) source: String,
    /// Flags of the message.
    pub(crate) flags: MessageFlags,
    /// Singular or plural translation body.
    pub(crate) body: MessageBody,
}

/// Represents a single message entry.
///
/// A `Message` is an owned value. Builders create detached messages, and passing one to
/// [`Catalog::append_or_update`](crate::catalog::Catalog::append_or_update) transfers ownership
/// into a [`Catalog`](crate::catalog::Catalog). Use
/// [`Catalog::detach_message`](crate::catalog::Catalog::detach_message) to transfer ownership back
/// out; attached messages are otherwise accessed through borrowed references or a temporary
/// [`MessageMut`](crate::catalog::MessageMut) view.
///
/// Key fields (`msgctxt`, `msgid` and `msgid_plural`) are represented by [`MessageKey`] and are
/// set through builders before insertion. Once attached, use
/// [`Catalog::rekey_message`](crate::catalog::Catalog::rekey_message) to change them; detached
/// messages can use [`Message::rekey`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    /// Key fields identifying the message.
    pub(crate) key: MessageKey,
    /// Message content that does not affect the catalog key.
    pub(crate) content: MessageContent,
}
