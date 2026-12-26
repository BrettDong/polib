//! Accessors and mutators for messages.

use crate::message::{
    Message, MessageBody, MessageContent, MessageFlags, MessageKey, MessagePluralityMismatchError,
};

impl MessageContent {
    /// Get the translation body of the message.
    pub(crate) fn body(&self) -> &MessageBody {
        &self.body
    }

    /// Is this message singular?
    #[inline]
    pub(crate) fn is_singular(&self) -> bool {
        matches!(self.body, MessageBody::Singular { .. })
    }

    /// Is this message plural?
    #[inline]
    pub(crate) fn is_plural(&self) -> bool {
        matches!(self.body, MessageBody::Plural { .. })
    }

    /// Is this message translated?
    ///
    /// A plural message is translated only when it has at least one form and every form is
    /// non-empty.
    pub(crate) fn is_translated(&self) -> bool {
        match &self.body {
            MessageBody::Singular { msgstr } => !msgstr.is_empty(),
            MessageBody::Plural { msgstr_plural } => {
                !msgstr_plural.is_empty() && msgstr_plural.iter().all(|x| !x.is_empty())
            }
        }
    }

    /// Is this message fuzzy?
    pub(crate) fn is_fuzzy(&self) -> bool {
        self.flags.is_fuzzy()
    }

    /// Get translator comments field of the message.
    pub(crate) fn translator_comments(&self) -> &str {
        &self.translator_comments
    }

    /// Get a mutable reference to the translator comments field of the message.
    pub(crate) fn translator_comments_mut(&mut self) -> &mut String {
        &mut self.translator_comments
    }

    /// Get extracted comments field of the message.
    pub(crate) fn extracted_comments(&self) -> &str {
        &self.extracted_comments
    }

    /// Get a mutable reference to the extracted comments field of the message.
    pub(crate) fn extracted_comments_mut(&mut self) -> &mut String {
        &mut self.extracted_comments
    }

    /// Get source code location field of the message.
    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    /// Get a mutable reference to the source code location field of the message.
    pub(crate) fn source_mut(&mut self) -> &mut String {
        &mut self.source
    }

    /// Get flags field of the message.
    pub(crate) fn flags(&self) -> &MessageFlags {
        &self.flags
    }

    /// Get a mutable reference to the flags field of the message.
    pub(crate) fn flags_mut(&mut self) -> &mut MessageFlags {
        &mut self.flags
    }

    /// Get msgstr field of the message, if this is a singular message.
    pub(crate) fn msgstr(&self) -> Option<&str> {
        match &self.body {
            MessageBody::Singular { msgstr } => Some(msgstr),
            MessageBody::Plural { .. } => None,
        }
    }

    /// Get a mutable reference to the msgstr field, if this is a singular message.
    pub(crate) fn msgstr_mut(&mut self) -> Option<&mut String> {
        match &mut self.body {
            MessageBody::Singular { msgstr } => Some(msgstr),
            MessageBody::Plural { .. } => None,
        }
    }

    /// Get msgstr_plural field of the message, if this is a plural message.
    pub(crate) fn msgstr_plural(&self) -> Option<&[String]> {
        match &self.body {
            MessageBody::Plural { msgstr_plural } => Some(msgstr_plural),
            MessageBody::Singular { .. } => None,
        }
    }

    /// Get a mutable reference to the msgstr_plural field, if this is a plural message.
    pub(crate) fn msgstr_plural_mut(&mut self) -> Option<&mut Vec<String>> {
        match &mut self.body {
            MessageBody::Plural { msgstr_plural } => Some(msgstr_plural),
            MessageBody::Singular { .. } => None,
        }
    }
}

impl Message {
    /// Get the key that identifies this message.
    pub fn key(&self) -> &MessageKey {
        &self.key
    }

    pub(crate) fn split_mut(&mut self) -> (&MessageKey, &mut MessageContent) {
        (&self.key, &mut self.content)
    }

    /// Change the key of this owned message, such as one detached from a catalog.
    ///
    /// Because this method consumes `self`, it cannot be used to bypass the catalog index for a
    /// message still stored in a [`Catalog`](crate::catalog::Catalog). Use
    /// [`Catalog::rekey_message`](crate::catalog::Catalog::rekey_message) for messages that remain
    /// in a catalog, and [`Catalog::append_or_update`](crate::catalog::Catalog::append_or_update)
    /// to insert a rekeyed detached message.
    ///
    /// Returns [`MessagePluralityMismatchError`] if the new key's plurality does not match the
    /// message body. The owned message is consumed even when an error is returned.
    pub fn rekey(mut self, key: MessageKey) -> Result<Self, MessagePluralityMismatchError> {
        if self.is_plural() != key.is_plural() {
            return Err(MessagePluralityMismatchError);
        }
        self.key = key;
        Ok(self)
    }

    /// Get the translation body of the message.
    pub fn body(&self) -> &MessageBody {
        self.content.body()
    }

    /// Is this message singular?
    #[inline]
    pub fn is_singular(&self) -> bool {
        self.content.is_singular()
    }

    /// Is this message plural?
    #[inline]
    pub fn is_plural(&self) -> bool {
        self.content.is_plural()
    }

    /// Is this message translated?
    ///
    /// A plural message is translated only when it has at least one form and every form is
    /// non-empty.
    pub fn is_translated(&self) -> bool {
        self.content.is_translated()
    }

    /// Is this message fuzzy?
    pub fn is_fuzzy(&self) -> bool {
        self.content.is_fuzzy()
    }

    /// Get translator comments field of the message.
    pub fn translator_comments(&self) -> &str {
        self.content.translator_comments()
    }

    /// Get a mutable reference to the translator comments field of the message.
    pub fn translator_comments_mut(&mut self) -> &mut String {
        self.content.translator_comments_mut()
    }

    /// Get extracted comments field of the message.
    pub fn extracted_comments(&self) -> &str {
        self.content.extracted_comments()
    }

    /// Get a mutable reference to the extracted comments field of the message.
    pub fn extracted_comments_mut(&mut self) -> &mut String {
        self.content.extracted_comments_mut()
    }

    /// Get source code location field of the message.
    pub fn source(&self) -> &str {
        self.content.source()
    }

    /// Get a mutable reference to the source code location field of the message.
    pub fn source_mut(&mut self) -> &mut String {
        self.content.source_mut()
    }

    /// Get flags field of the message.
    pub fn flags(&self) -> &MessageFlags {
        self.content.flags()
    }

    /// Get a mutable reference to the flags field of the message.
    pub fn flags_mut(&mut self) -> &mut MessageFlags {
        self.content.flags_mut()
    }

    /// Get context field of the message.
    #[inline]
    pub fn msgctxt(&self) -> Option<&str> {
        self.key.msgctxt()
    }

    /// Get msgid field of the message.
    #[inline]
    pub fn msgid(&self) -> &str {
        self.key.msgid()
    }

    /// Get msgid_plural field of the message, if this is a plural message.
    #[inline]
    pub fn msgid_plural(&self) -> Option<&str> {
        self.key.msgid_plural()
    }

    /// Get msgstr field of the message, if this is a singular message.
    pub fn msgstr(&self) -> Option<&str> {
        self.content.msgstr()
    }

    /// Get a mutable reference to the msgstr field, if this is a singular message.
    pub fn msgstr_mut(&mut self) -> Option<&mut String> {
        self.content.msgstr_mut()
    }

    /// Get msgstr_plural field of the message, if this is a plural message.
    pub fn msgstr_plural(&self) -> Option<&[String]> {
        self.content.msgstr_plural()
    }

    /// Get a mutable reference to the msgstr_plural field, if this is a plural message.
    pub fn msgstr_plural_mut(&mut self) -> Option<&mut Vec<String>> {
        self.content.msgstr_plural_mut()
    }
}
