//! Defines `Catalog` struct and its iterators.

mod iterator;

use crate::message::{Message, MessageKey, MessagePluralityMismatchError};
use crate::metadata::CatalogMetadata;
pub use iterator::{Iter, IterMut};
use std::collections::btree_map::BTreeMap;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

const COMPACTION_MIN_DEAD: usize = 64;
const COMPACTION_RATIO: usize = 4;

/// Error returned when rekeying a message fails.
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

/// `Catalog` struct represents a collection of _Messages_ stored in a `.po` or `.mo` file.
///
/// Equality compares the logical contents in message insertion order, ignoring any internal
/// tombstones left by lazy deletion. Cloning produces a compact catalog without tombstones.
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

    /// Create a new catalog with a given metadata.
    pub fn new(metadata: CatalogMetadata) -> Self {
        Self {
            metadata,
            ..Self::empty()
        }
    }

    /// Count number of messages in the catalog.
    pub fn count(&self) -> usize {
        self.live_count
    }

    /// Is the catalog empty?
    pub fn is_empty(&self) -> bool {
        self.live_count == 0
    }

    /// Get an iterator over immutable messages in the catalog.
    pub fn messages(&self) -> Iter<'_> {
        Iter::begin(self)
    }

    /// Get an iterator over messages in the catalog that allows mutating message content in-place.
    ///
    /// Structural changes such as deleting messages or changing message keys must be performed
    /// through methods on `Catalog`, so the catalog's internal index stays consistent.
    pub fn messages_mut(&mut self) -> IterMut<'_> {
        IterMut::begin(self)
    }

    /// Iterate messages in canonical key order.
    pub(crate) fn messages_by_key(&self) -> impl Iterator<Item = &Message> + '_ {
        self.map
            .values()
            .filter_map(|&index| self.messages[index].as_ref())
    }

    /// Find a message in the catalog by its key. Returns None if the message is not found.
    pub fn find_message(&self, key: &MessageKey) -> Option<&Message> {
        let &index = self.map.get(key)?;
        self.messages.get(index)?.as_ref()
    }

    /// Find a message in the catalog by its key and get a mutable reference.
    /// Returns None if the message is not found.
    ///
    /// The returned reference allows mutating message content. Use [`Catalog::rekey_message`] to
    /// change the message key fields.
    pub fn find_message_mut(&mut self, key: &MessageKey) -> Option<&mut Message> {
        let &index = self.map.get(key)?;
        self.messages.get_mut(index)?.as_mut()
    }

    /// Delete a message from the catalog by its key.
    /// Returns true if the message is found and deleted. Returns false if the message does not
    /// exist in the catalog.
    pub fn delete_message(&mut self, key: &MessageKey) -> bool {
        let Some(index) = self.map.remove(key) else {
            return false;
        };
        self.messages[index] = None;
        self.live_count -= 1;
        self.maybe_compact();
        true
    }

    /// Detach a message from the catalog by its key and get the `Message` object as return value.
    /// If the message does not exist then returns None.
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

    /// Change the key of a message while keeping the catalog index consistent.
    ///
    /// `old_key` identifies the message to rekey. The plurality of `new_key` must match the
    /// message body.
    ///
    /// Returns an error if the original message does not exist, the new key conflicts with an
    /// existing message, or the plurality does not match the message body.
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
    pub fn retain<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&Message) -> bool,
    {
        self.retain_internal(|message| predicate(message));
    }

    /// Keep only messages for which `predicate` returns `true`, allowing mutation of retained
    /// message content and updating the catalog index accordingly.
    pub fn retain_mut<F>(&mut self, predicate: F)
    where
        F: FnMut(&mut Message) -> bool,
    {
        self.retain_internal(predicate);
    }

    fn retain_internal<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&mut Message) -> bool,
    {
        let old_len = self.messages.len();
        let mut remap = vec![usize::MAX; old_len];
        let mut write = 0usize;

        for read in 0..old_len {
            let Some(mut message) = self.messages[read].take() else {
                continue;
            };
            if predicate(&mut message) {
                remap[read] = write;
                self.messages[write] = Some(message);
                write += 1;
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

    /// Append a new message to the end of the catalog.
    /// If a message with the exact same `msgctxt`, `msgid` and `msgid_plural` fields already exists
    /// in the catalog, then that message is replaced instead.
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
