//! Translation catalogs and iterators over their messages.
//!
//! ```
//! use polib::catalog::Catalog;
//! use polib::message::{Message, MessageKey};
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
//! // Mutate message content in place.
//! let hello = MessageKey::singular("Hello");
//! if let Some(mut message) = catalog.find_message_mut(&hello) {
//!     if let Some(msgstr) = message.msgstr_mut() {
//!         *msgstr = "Hi".to_string();
//!     }
//! }
//!
//! // Detach a message, rekey it, and insert it again.
//! let detached = catalog.detach_message(&hello).unwrap();
//! let rekeyed = detached
//!     .rekey(MessageKey::singular_with_context("Context", "Good"))
//!     .unwrap();
//! catalog.append_or_update(rekeyed);
//!
//! // Filter messages and rekey one in place.
//! catalog.retain(|message| message.is_translated() && !message.is_fuzzy());
//! catalog
//!     .rekey_message(
//!         &MessageKey::singular_with_context("Context", "Good"),
//!         MessageKey::singular_with_context("New Context", "Great"),
//!     )
//!     .unwrap();
//! assert!(catalog
//!     .find_message(&MessageKey::singular_with_context("New Context", "Great"))
//!     .is_some());
//! ```

mod iterator;

use crate::message::{Message, MessageKey, MessagePluralityMismatchError};
use crate::metadata::CatalogMetadata;
pub use iterator::{Iter, IterMut, MessageMut};
use std::collections::btree_map::BTreeMap;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

const COMPACTION_MIN_DEAD: usize = 64;
const COMPACTION_RATIO: usize = 4;

/// Error returned when rekeying a message fails.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RekeyError {
    /// No message with the original key exists in the catalog.
    MessageNotFound,
    /// A message with the new key already exists in the catalog.
    DuplicateKey,
    /// The new key's plurality (singular/plural) does not match the message body.
    PluralityMismatch(MessagePluralityMismatchError),
}

impl Display for RekeyError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            RekeyError::MessageNotFound => write!(f, "message not found"),
            RekeyError::DuplicateKey => write!(f, "a message with the new key already exists"),
            RekeyError::PluralityMismatch(error) => write!(f, "{error}"),
        }
    }
}

impl Error for RekeyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            RekeyError::PluralityMismatch(error) => Some(error),
            RekeyError::MessageNotFound | RekeyError::DuplicateKey => None,
        }
    }
}

impl From<MessagePluralityMismatchError> for RekeyError {
    fn from(error: MessagePluralityMismatchError) -> Self {
        Self::PluralityMismatch(error)
    }
}

/// A collection of [`Message`] entries.
///
/// A catalog owns the messages inserted into it. [`Catalog::append_or_update`] takes ownership of
/// a detached [`Message`] (or replaces an existing message with the same key in place),
/// [`Catalog::detach_message`] transfers ownership back to the caller, and
/// [`Catalog::delete_message`] drops the message.
///
/// Catalogs can be read from or written to `.po` files and written to `.mo` files. Equality
/// compares logical contents in message insertion order, ignoring internal tombstones left by
/// lazy deletion. Cloning produces a compact catalog without tombstones.
pub struct Catalog {
    /// Pre-header section often containing translation contributors
    pub preheader: Vec<String>,
    /// Metadata of the catalog.
    pub metadata: CatalogMetadata,
    pub(crate) messages: Vec<Option<Message>>,
    pub(crate) map: BTreeMap<MessageKey, usize>,
    pub(crate) live_count: usize,
}

impl Clone for Catalog {
    fn clone(&self) -> Self {
        let mut messages = Vec::with_capacity(self.live_count);
        let mut map = BTreeMap::new();
        for message in self.messages() {
            let message = message.clone();
            let index = messages.len();
            map.insert(MessageKey::from(&message), index);
            messages.push(Some(message));
        }
        let live_count = messages.len();
        Self {
            preheader: self.preheader.clone(),
            metadata: self.metadata.clone(),
            messages,
            map,
            live_count,
        }
    }
}

impl Debug for Catalog {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let messages: Vec<&Message> = self.messages().collect();
        f.debug_struct("Catalog")
            .field("preheader", &self.preheader)
            .field("metadata", &self.metadata)
            .field("messages", &messages)
            .finish()
    }
}

impl PartialEq for Catalog {
    fn eq(&self, other: &Self) -> bool {
        self.preheader == other.preheader
            && self.metadata == other.metadata
            && self.messages().eq(other.messages())
    }
}

impl Eq for Catalog {}

impl Catalog {
    pub(crate) fn empty() -> Self {
        Self {
            preheader: vec![],
            metadata: CatalogMetadata::default(),
            messages: vec![],
            map: BTreeMap::new(),
            live_count: 0,
        }
    }

    /// Create an empty catalog with the given metadata.
    pub fn new(metadata: CatalogMetadata) -> Self {
        Self {
            metadata,
            ..Self::empty()
        }
    }

    /// Return the number of messages in the catalog.
    pub fn count(&self) -> usize {
        self.live_count
    }

    /// Return `true` if the catalog contains no messages.
    pub fn is_empty(&self) -> bool {
        self.live_count == 0
    }

    /// Iterate over borrowed messages in insertion order. Ownership remains with the catalog.
    pub fn messages(&self) -> Iter<'_> {
        Iter::begin(self)
    }

    /// Iterate over messages in insertion order, allowing in-place mutation of message content.
    ///
    /// Each item is a temporary [`MessageMut`] view that borrows the message from the catalog,
    /// exposing the key read-only and the content mutably. Structural changes such as deleting,
    /// detaching, or rekeying messages must be performed through methods on `Catalog`, so the
    /// catalog's internal index stays consistent.
    pub fn messages_mut(&mut self) -> IterMut<'_> {
        IterMut::begin(self)
    }

    /// Iterate messages in canonical key order.
    pub(crate) fn messages_by_key(&self) -> impl Iterator<Item = &Message> + '_ {
        self.map
            .values()
            .filter_map(|&index| self.messages.get(index)?.as_ref())
    }

    /// Find a message by its key and borrow it, or `None` if it is not in the catalog.
    pub fn find_message(&self, key: &MessageKey) -> Option<&Message> {
        let &index = self.map.get(key)?;
        self.messages.get(index)?.as_ref()
    }

    /// Find a message by its key and get a temporary mutable view, or `None` if it is not in the
    /// catalog.
    ///
    /// The returned [`MessageMut`] borrows the message, exposes the key read-only, and allows
    /// mutating message content. Use [`Catalog::rekey_message`] to change the message key fields.
    pub fn find_message_mut(&mut self, key: &MessageKey) -> Option<MessageMut<'_>> {
        let &index = self.map.get(key)?;
        let message = self.messages.get_mut(index)?.as_mut()?;
        let (msg_key, content) = message.split_mut();
        Some(MessageMut::new(msg_key, content))
    }

    /// Delete a message by its key, dropping it and returning `true` if it was found.
    pub fn delete_message(&mut self, key: &MessageKey) -> bool {
        let Some(index) = self.map.remove(key) else {
            return false;
        };
        self.messages[index] = None;
        self.live_count -= 1;
        self.maybe_compact();
        true
    }

    /// Detach a message by its key and transfer ownership to the caller, or return `None` if it
    /// is not in the catalog.
    ///
    /// The returned [`Message`] is detached and can be rekeyed with [`Message::rekey`] or
    /// reinserted with [`Catalog::append_or_update`].
    pub fn detach_message(&mut self, key: &MessageKey) -> Option<Message> {
        let index = self.map.remove(key)?;
        let message = self.messages[index].take()?;
        self.live_count -= 1;
        self.maybe_compact();
        Some(message)
    }

    /// Compact away vacated message slots when enough tombstones have accumulated.
    fn maybe_compact(&mut self) {
        let len = self.messages.len();
        let dead = len - self.live_count;
        if dead >= COMPACTION_MIN_DEAD && dead >= len / COMPACTION_RATIO {
            self.compact();
        }
    }

    fn compact(&mut self) {
        let old_len = self.messages.len();
        let mut remap = vec![0usize; old_len];
        let mut write = 0usize;
        for read in 0..old_len {
            if let Some(message) = self.messages[read].take() {
                remap[read] = write;
                self.messages[write] = Some(message);
                write += 1;
            }
        }
        self.messages.truncate(write);
        for index in self.map.values_mut() {
            *index = remap[*index];
        }
    }

    /// Change the key of an attached message while keeping the catalog index consistent.
    ///
    /// `old_key` identifies the message to rekey. The plurality of `new_key` must match the
    /// message body.
    ///
    /// # Errors
    ///
    /// Returns [`RekeyError::MessageNotFound`] if `old_key` is not present,
    /// [`RekeyError::DuplicateKey`] if `new_key` is already used, or
    /// [`RekeyError::PluralityMismatch`] if the new key's plurality does not match the message.
    pub fn rekey_message(
        &mut self,
        old_key: &MessageKey,
        new_key: MessageKey,
    ) -> Result<(), RekeyError> {
        let Some(&index) = self.map.get(old_key) else {
            return Err(RekeyError::MessageNotFound);
        };
        let message = self
            .messages
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or(RekeyError::MessageNotFound)?;

        if message.is_plural() != new_key.is_plural() {
            return Err(MessagePluralityMismatchError.into());
        }

        if &new_key != old_key {
            if self.map.contains_key(&new_key) {
                return Err(RekeyError::DuplicateKey);
            }
            message.key = new_key.clone();
            self.map.remove(old_key);
            self.map.insert(new_key, index);
        }
        Ok(())
    }

    /// Keep only messages for which `predicate` returns `true`, updating the catalog index accordingly.
    ///
    /// If `predicate` panics, the catalog's structural state (messages, index, and live count)
    /// remains unchanged, although any side effects performed by the predicate are not rolled back.
    pub fn retain<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&Message) -> bool,
    {
        self.retain_internal(|message| predicate(message));
    }

    /// Keep only messages for which `predicate` returns `true`, allowing mutation of retained
    /// message content and updating the catalog index accordingly.
    ///
    /// If `predicate` panics, the catalog's structural state (messages, index, and live count)
    /// remains unchanged, although content changes made to messages visited before the panic are
    /// not rolled back.
    pub fn retain_mut<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&mut MessageMut<'_>) -> bool,
    {
        self.retain_internal(|message| {
            let (key, content) = message.split_mut();
            let mut view = MessageMut::new(key, content);
            predicate(&mut view)
        });
    }

    fn retain_internal<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&mut Message) -> bool,
    {
        let old_len = self.messages.len();
        let mut keep = vec![false; old_len];

        // Run the user predicate first without moving messages or touching the index. If the
        // predicate panics, the catalog's structural invariants remain intact.
        for read in 0..old_len {
            if let Some(message) = self.messages[read].as_mut() {
                keep[read] = predicate(message);
            }
        }

        // No user callback runs beyond this point.
        let mut remap = vec![usize::MAX; old_len];
        let mut write = 0usize;

        for read in 0..old_len {
            if let Some(message) = self.messages[read].take() {
                if keep[read] {
                    remap[read] = write;
                    self.messages[write] = Some(message);
                    write += 1;
                }
            }
        }
        self.messages.truncate(write);
        self.live_count = write;

        self.map.retain(|_, index| {
            let new = remap[*index];
            if new == usize::MAX {
                false
            } else {
                *index = new;
                true
            }
        });
    }

    /// Transfer ownership of a detached message into the catalog, appending it or replacing an
    /// existing message with the same key in place.
    pub fn append_or_update(&mut self, m: Message) {
        let key = MessageKey::from(&m);
        if let Some(&index) = self.map.get(&key) {
            self.messages[index] = Some(m);
        } else {
            let index = self.messages.len();
            self.messages.push(Some(m));
            self.map.insert(key, index);
            self.live_count += 1;
        }
    }
}
