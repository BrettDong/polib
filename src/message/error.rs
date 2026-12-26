//! Error types for messages.

use std::error::Error;
use std::fmt::{Display, Formatter};

/// Error returned when a message key's plurality (singular/plural) does not match the message body.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessagePluralityMismatchError;

impl Display for MessagePluralityMismatchError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "message key plurality does not match message body")
    }
}

impl Error for MessagePluralityMismatchError {}
