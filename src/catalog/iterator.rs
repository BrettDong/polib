//! Iterators over catalog messages.

use crate::catalog::Catalog;
use crate::message::{Message, MessageBody, MessageContent, MessageFlags, MessageKey};
use std::fmt::{self, Debug, Formatter};
use std::iter::FusedIterator;

/// An immutable iterator over live messages in insertion order.
#[derive(Clone)]
pub struct Iter<'a> {
    inner: std::slice::Iter<'a, Option<Message>>,
    remaining: usize,
}

impl<'a> Iter<'a> {
    pub(crate) fn begin(catalog: &'a Catalog) -> Self {
        Self {
            inner: catalog.messages.iter(),
            remaining: catalog.live_count,
        }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a Message;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.inner.by_ref() {
            if let Some(message) = slot.as_ref() {
                self.remaining -= 1;
                return Some(message);
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl DoubleEndedIterator for Iter<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(slot) = self.inner.next_back() {
            if let Some(message) = slot.as_ref() {
                self.remaining -= 1;
                return Some(message);
            }
        }
        None
    }
}

impl ExactSizeIterator for Iter<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for Iter<'_> {}

/// A temporary mutable view of an attached message in a catalog.
///
/// A `MessageMut<'_>` borrows the message from the catalog and does not own it. The key is
/// read-only while content fields can be modified through the accessor methods. It cannot delete,
/// detach, or rekey the message; use [`Catalog::delete_message`], [`Catalog::detach_message`], or
/// [`Catalog::rekey_message`].
pub struct MessageMut<'a> {
    key: &'a MessageKey,
    content: &'a mut MessageContent,
}

impl<'a> MessageMut<'a> {
    pub(crate) fn new(key: &'a MessageKey, content: &'a mut MessageContent) -> Self {
        Self { key, content }
    }

    /// Get the immutable key of the message.
    pub fn key(&self) -> &MessageKey {
        self.key
    }

    /// Get the context field of the message.
    pub fn msgctxt(&self) -> Option<&str> {
        self.key.msgctxt()
    }

    /// Get the msgid field of the message.
    pub fn msgid(&self) -> &str {
        self.key.msgid()
    }

    /// Get the msgid_plural field of the message, if this is a plural message.
    pub fn msgid_plural(&self) -> Option<&str> {
        self.key.msgid_plural()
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

impl Debug for MessageMut<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageMut")
            .field("key", &self.key)
            .field("content", &self.content)
            .finish()
    }
}

/// A mutable iterator over live messages in insertion order.
pub struct IterMut<'a> {
    inner: std::slice::IterMut<'a, Option<Message>>,
    remaining: usize,
}

impl<'a> IterMut<'a> {
    pub(crate) fn begin(catalog: &'a mut Catalog) -> Self {
        let remaining = catalog.live_count;
        Self {
            inner: catalog.messages.iter_mut(),
            remaining,
        }
    }
}

impl<'a> Iterator for IterMut<'a> {
    type Item = MessageMut<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.inner.by_ref() {
            if let Some(message) = slot.as_mut() {
                self.remaining -= 1;
                let (key, content) = message.split_mut();
                return Some(MessageMut::new(key, content));
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl DoubleEndedIterator for IterMut<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(slot) = self.inner.next_back() {
            if let Some(message) = slot.as_mut() {
                self.remaining -= 1;
                let (key, content) = message.split_mut();
                return Some(MessageMut::new(key, content));
            }
        }
        None
    }
}

impl ExactSizeIterator for IterMut<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for IterMut<'_> {}
