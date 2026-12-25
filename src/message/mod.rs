//! Defines `Message` struct and its accessors.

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

/// Represents a single message entry.
///
/// Key fields (`msgctxt`, `msgid` and `msgid_plural`) are represented by [`MessageKey`] and are
/// set through the message builders before inserting a message into a
/// [`Catalog`](crate::catalog::Catalog). After insertion, use
/// [`Catalog::rekey_message`](crate::catalog::Catalog::rekey_message) to change them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    /// Translator comments of the message.
    pub(crate) translator_comments: String,
    /// Developer comments of the message.
    pub(crate) extracted_comments: String,
    /// Source code location of the message.
    pub(crate) source: String,
    /// Flags of the message.
    pub(crate) flags: MessageFlags,
    /// Key fields identifying the message.
    pub(crate) key: MessageKey,
    /// Singular or plural translation body.
    pub(crate) body: MessageBody,
}
