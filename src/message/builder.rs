use crate::message::{Message, MessageBody, MessageContent, MessageFlags, MessageKey};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CommonFields {
    translator_comments: String,
    extracted_comments: String,
    source: String,
    flags: MessageFlags,
    msgctxt: String,
    msgid: String,
}

/// Builder for a singular [`Message`], created by [`Message::build_singular`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SingularMessageBuilder {
    fields: CommonFields,
    msgstr: String,
}

/// Builder for a plural [`Message`], created by [`Message::build_plural`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluralMessageBuilder {
    fields: CommonFields,
    msgid_plural: String,
    msgstr_plural: Vec<String>,
}

impl Message {
    /// Start building a singular message.
    pub fn build_singular() -> SingularMessageBuilder {
        SingularMessageBuilder {
            fields: CommonFields::default(),
            msgstr: String::new(),
        }
    }

    /// Start building a plural message.
    pub fn build_plural() -> PluralMessageBuilder {
        PluralMessageBuilder {
            fields: CommonFields::default(),
            msgid_plural: String::new(),
            msgstr_plural: Vec::new(),
        }
    }
}

macro_rules! common_builder_methods {
    ($builder:ty) => {
        impl $builder {
            /// Set the translator comments field.
            pub fn with_translator_comments(mut self, comments: impl Into<String>) -> Self {
                self.fields.translator_comments = comments.into();
                self
            }

            /// Set the extracted comments field.
            pub fn with_extracted_comments(mut self, comments: impl Into<String>) -> Self {
                self.fields.extracted_comments = comments.into();
                self
            }

            /// Set the source field.
            pub fn with_source(mut self, source: impl Into<String>) -> Self {
                self.fields.source = source.into();
                self
            }

            /// Set the flags field.
            pub fn with_flags(mut self, flags: MessageFlags) -> Self {
                self.fields.flags = flags;
                self
            }

            /// Set the `msgctxt` field. An empty value is normalized to no context.
            pub fn with_msgctxt(mut self, msgctxt: impl Into<String>) -> Self {
                self.fields.msgctxt = msgctxt.into();
                self
            }

            /// Set the msgid field.
            pub fn with_msgid(mut self, msgid: impl Into<String>) -> Self {
                self.fields.msgid = msgid.into();
                self
            }
        }
    };
}

common_builder_methods!(SingularMessageBuilder);
common_builder_methods!(PluralMessageBuilder);

impl SingularMessageBuilder {
    /// Set the msgstr field.
    pub fn with_msgstr(mut self, msgstr: impl Into<String>) -> Self {
        self.msgstr = msgstr.into();
        self
    }

    /// Finish building the singular message.
    pub fn build(self) -> Message {
        Message {
            key: MessageKey::new(Some(self.fields.msgctxt.as_str()), &self.fields.msgid, None),
            content: MessageContent {
                translator_comments: self.fields.translator_comments,
                extracted_comments: self.fields.extracted_comments,
                source: self.fields.source,
                flags: self.fields.flags,
                body: MessageBody::Singular {
                    msgstr: self.msgstr,
                },
            },
        }
    }
}

impl PluralMessageBuilder {
    /// Set the `msgid_plural` field.
    pub fn with_msgid_plural(mut self, msgid_plural: impl Into<String>) -> Self {
        self.msgid_plural = msgid_plural.into();
        self
    }

    /// Set the plural translation forms.
    ///
    /// Entries correspond to `msgstr[0]`, `msgstr[1]`, ... and their count should match the
    /// target language's `nplurals`.
    pub fn with_msgstr_plural(mut self, msgstr_plural: Vec<String>) -> Self {
        self.msgstr_plural = msgstr_plural;
        self
    }

    /// Finish building the plural message.
    pub fn build(self) -> Message {
        Message {
            key: MessageKey::new(
                Some(self.fields.msgctxt.as_str()),
                &self.fields.msgid,
                Some(self.msgid_plural.as_str()),
            ),
            content: MessageContent {
                translator_comments: self.fields.translator_comments,
                extracted_comments: self.fields.extracted_comments,
                source: self.fields.source,
                flags: self.fields.flags,
                body: MessageBody::Plural {
                    msgstr_plural: self.msgstr_plural,
                },
            },
        }
    }
}
