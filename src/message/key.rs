//! Defines `MessageKey` type.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::message::Message;

/// Identifies a message by its `msgctxt`, `msgid` and `msgid_plural` fields.
///
/// Empty `msgctxt` values are normalized to `None`.
///
/// Internally the key is stored once in GNU gettext canonical form
/// (`msgctxt \x04 msgid \x00 msgid_plural`) with field boundaries recorded as lengths.
/// The canonical string is reference-counted so cloned keys share the same allocation.
/// Ordering and hashing are also based on this canonical encoding, matching the original-string
/// order required by MO files.
///
/// Field values must not contain the embedded NUL (`\0`) or context separator (`\u{0004}`)
/// bytes, since those bytes are reserved by the canonical encoding.
#[derive(Clone)]
pub struct MessageKey {
    canonical: Arc<str>,
    msgid_start: usize,
    msgid_len: usize,
}

impl MessageKey {
    /// Create a message key from its components.
    ///
    /// An empty `msgctxt` is treated as no context.
    pub fn new(msgctxt: Option<&str>, msgid: &str, msgid_plural: Option<&str>) -> Self {
        let msgctxt = msgctxt.filter(|context| !context.is_empty());
        let msgctxt_len = msgctxt.map_or(0, str::len);
        let msgid_len = msgid.len();
        let msgid_start = if msgctxt.is_some() {
            msgctxt_len + 1
        } else {
            0
        };
        let capacity = msgid_start + msgid_len + msgid_plural.map_or(0, |plural| 1 + plural.len());

        const INLINE_CAPACITY: usize = 128;

        let canonical: Arc<str> = if capacity <= INLINE_CAPACITY {
            let mut buffer = [0u8; INLINE_CAPACITY];
            let mut cursor = 0usize;
            if let Some(msgctxt) = msgctxt {
                let bytes = msgctxt.as_bytes();
                buffer[cursor..cursor + bytes.len()].copy_from_slice(bytes);
                cursor += bytes.len();
                buffer[cursor] = b'\x04';
                cursor += 1;
            }
            let bytes = msgid.as_bytes();
            buffer[cursor..cursor + bytes.len()].copy_from_slice(bytes);
            cursor += bytes.len();
            if let Some(msgid_plural) = msgid_plural {
                buffer[cursor] = b'\x00';
                cursor += 1;
                let bytes = msgid_plural.as_bytes();
                buffer[cursor..cursor + bytes.len()].copy_from_slice(bytes);
                cursor += bytes.len();
            }
            let canonical =
                std::str::from_utf8(&buffer[..cursor]).expect("message key is valid UTF-8");
            Arc::from(canonical)
        } else {
            let mut canonical = String::with_capacity(capacity);
            if let Some(msgctxt) = msgctxt {
                canonical.push_str(msgctxt);
                canonical.push('\u{0004}');
            }
            canonical.push_str(msgid);
            if let Some(msgid_plural) = msgid_plural {
                canonical.push('\u{0000}');
                canonical.push_str(msgid_plural);
            }
            Arc::from(canonical)
        };

        Self {
            canonical,
            msgid_start,
            msgid_len,
        }
    }

    /// Create a key for a singular message without context.
    pub fn singular(msgid: &str) -> Self {
        Self::new(None, msgid, None)
    }

    /// Create a key for a plural message without context.
    pub fn plural(msgid: &str, msgid_plural: &str) -> Self {
        Self::new(None, msgid, Some(msgid_plural))
    }

    /// Create a key for a singular message with context.
    pub fn singular_with_context(msgctxt: &str, msgid: &str) -> Self {
        Self::new(Some(msgctxt), msgid, None)
    }

    /// Create a key for a plural message with context.
    pub fn plural_with_context(msgctxt: &str, msgid: &str, msgid_plural: &str) -> Self {
        Self::new(Some(msgctxt), msgid, Some(msgid_plural))
    }

    /// Get the context field.
    #[inline]
    pub fn msgctxt(&self) -> Option<&str> {
        if self.msgid_start == 0 {
            None
        } else {
            Some(&self.canonical[..self.msgid_start - 1])
        }
    }

    /// Get the msgid field.
    #[inline]
    pub fn msgid(&self) -> &str {
        &self.canonical[self.msgid_start..self.msgid_start + self.msgid_len]
    }

    /// Get the msgid_plural field.
    #[inline]
    pub fn msgid_plural(&self) -> Option<&str> {
        let end = self.msgid_start + self.msgid_len;
        if end < self.canonical.len() {
            Some(&self.canonical[end + 1..])
        } else {
            None
        }
    }

    /// Is this key for a plural message?
    #[inline]
    pub fn is_plural(&self) -> bool {
        self.msgid_start + self.msgid_len < self.canonical.len()
    }
}

impl From<&Message> for MessageKey {
    fn from(message: &Message) -> Self {
        message.key.clone()
    }
}

impl std::fmt::Debug for MessageKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageKey")
            .field("msgctxt", &self.msgctxt())
            .field("msgid", &self.msgid())
            .field("msgid_plural", &self.msgid_plural())
            .finish()
    }
}

impl PartialEq for MessageKey {
    fn eq(&self, other: &Self) -> bool {
        self.canonical.as_ref() == other.canonical.as_ref()
    }
}

impl Eq for MessageKey {}

impl PartialOrd for MessageKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MessageKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.canonical.as_ref().cmp(other.canonical.as_ref())
    }
}

impl Hash for MessageKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.canonical.as_ref().hash(state);
    }
}

#[cfg(test)]
mod test {
    use crate::message::{Message, MessageKey};

    #[test]
    fn test_singular_message_key_without_ctxt() {
        let message = Message::build_singular().with_msgid("ID").build();
        let key = MessageKey::from(&message);
        assert_eq!("ID", key.msgid());
        assert!(!key.is_plural());
        assert_eq!(None, key.msgctxt());
        assert_eq!(None, key.msgid_plural());
    }

    #[test]
    fn test_singular_message_key_with_ctxt() {
        let message = Message::build_singular()
            .with_msgctxt("CTXT")
            .with_msgid("ID")
            .build();
        let key = MessageKey::from(&message);
        assert_eq!(Some("CTXT"), key.msgctxt());
        assert_eq!("ID", key.msgid());
        assert_eq!(None, key.msgid_plural());
    }

    #[test]
    fn test_plural_message_key() {
        let message = Message::build_plural()
            .with_msgid("Book")
            .with_msgid_plural("Books")
            .build();
        let key = MessageKey::from(&message);
        assert_eq!(None, key.msgctxt());
        assert_eq!("Book", key.msgid());
        assert_eq!(Some("Books"), key.msgid_plural());
        assert!(key.is_plural());
    }

    #[test]
    fn test_empty_context_is_normalized() {
        let key = MessageKey::new(Some(""), "ID", None);
        assert_eq!(None, key.msgctxt());
        assert_eq!(key, MessageKey::new(None, "ID", None));
    }

    #[test]
    fn test_convenience_constructors() {
        let singular = MessageKey::singular("Hello");
        assert_eq!(None, singular.msgctxt());
        assert_eq!("Hello", singular.msgid());
        assert_eq!(None, singular.msgid_plural());

        let plural = MessageKey::plural("Book", "Books");
        assert_eq!(None, plural.msgctxt());
        assert_eq!("Book", plural.msgid());
        assert_eq!(Some("Books"), plural.msgid_plural());

        let singular_context = MessageKey::singular_with_context("ctx", "Hello");
        assert_eq!(Some("ctx"), singular_context.msgctxt());
        assert_eq!("Hello", singular_context.msgid());
        assert_eq!(None, singular_context.msgid_plural());

        let plural_context = MessageKey::plural_with_context("ctx", "Book", "Books");
        assert_eq!(Some("ctx"), plural_context.msgctxt());
        assert_eq!("Book", plural_context.msgid());
        assert_eq!(Some("Books"), plural_context.msgid_plural());

        assert_eq!(
            MessageKey::singular_with_context("", "Hello"),
            MessageKey::singular("Hello")
        );
        assert_eq!(
            plural_context,
            MessageKey::new(Some("ctx"), "Book", Some("Books"))
        );
    }

    #[test]
    fn test_key_order_matches_canonical_encoding() {
        // Canonical encoded order: "0\x04x" < "CTXT\x04ID" < "CTXT\x04ID\x00IDs"
        // < "a" < "a\x00as". This intentionally differs from tuple field order.
        let keys = [
            MessageKey::new(Some("0"), "x", None),
            MessageKey::new(Some("CTXT"), "ID", None),
            MessageKey::new(Some("CTXT"), "ID", Some("IDs")),
            MessageKey::new(None, "a", None),
            MessageKey::new(None, "a", Some("as")),
        ];
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));

        let mut shuffled = [
            keys[4].clone(),
            keys[2].clone(),
            keys[0].clone(),
            keys[3].clone(),
            keys[1].clone(),
        ];
        shuffled.sort();
        assert_eq!(keys, shuffled);
    }

    #[test]
    fn test_debug_uses_logical_fields() {
        let key = MessageKey::plural_with_context("ctx", "Book", "Books");
        let debug = format!("{key:?}");
        assert!(debug.contains("msgctxt: Some(\"ctx\")"));
        assert!(debug.contains("msgid: \"Book\""));
        assert!(debug.contains("msgid_plural: Some(\"Books\")"));
        assert!(!debug.contains("canonical"));
        assert!(!debug.contains("msgid_start"));
    }

    #[test]
    fn test_key_inline_and_heap_boundaries() {
        for length in [127, 128, 129, 256] {
            let msgid = "a".repeat(length);
            let key = MessageKey::singular(&msgid);
            assert_eq!(key.msgid(), msgid);
            assert_eq!(key.msgctxt(), None);
            assert_eq!(key.msgid_plural(), None);
            assert!(!key.is_plural());
        }
    }

    #[test]
    fn test_key_multibyte_utf8_boundaries() {
        let msgctxt = "上下文";
        let msgid = "你好世界";
        let msgid_plural = "多个形式";
        let key = MessageKey::plural_with_context(msgctxt, msgid, msgid_plural);
        assert_eq!(key.msgctxt(), Some(msgctxt));
        assert_eq!(key.msgid(), msgid);
        assert_eq!(key.msgid_plural(), Some(msgid_plural));
        assert!(key.is_plural());

        let long_msgid = "你".repeat(50);
        let key = MessageKey::plural_with_context(msgctxt, &long_msgid, msgid_plural);
        assert_eq!(key.msgctxt(), Some(msgctxt));
        assert_eq!(key.msgid(), long_msgid);
        assert_eq!(key.msgid_plural(), Some(msgid_plural));
    }
}
