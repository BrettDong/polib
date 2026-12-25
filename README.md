# `polib`

[![crates.io](https://img.shields.io/crates/v/polib.svg)](https://crates.io/crates/polib)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
![GitHub Actions](https://github.com/BrettDong/polib/actions/workflows/test.yaml/badge.svg)

A Rust library to read, manipulate and write GNU gettext translation data in `.po` format.

## Basic Concepts

A **Message** represents a translation of a text entry from the source language to a target language. 

A **Catalog** holds a collection of _Messages_, and is stored in a `.po` file. 

A **MessageKey** identifies a message by its `msgctxt`, `msgid` and `msgid_plural` fields. Empty
contexts are normalized to `None`.

## Example

### Iterate over messages in a `.po` file

```rust
use polib::message::MessageBody;
use polib::po_file;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let catalog = po_file::parse(Path::new("foo.po"))?;
    for message in catalog.messages() {
        if !message.is_translated() {
            println!("{} is untranslated", message.msgid());
            continue;
        }
        match message.body() {
            MessageBody::Singular { msgstr } => {
                println!("{} => {}", message.msgid(), msgstr);
            }
            MessageBody::Plural { msgstr_plural } => {
                println!("{} => {}", message.msgid(), msgstr_plural.join(", "));
            }
        }
    }
    Ok(())
}
```

Messages can be built with type-specific builders:

```rust
use polib::message::Message;

let singular = Message::build_singular()
    .with_msgid("Hello")
    .with_msgstr("你好")
    .build();

let plural = Message::build_plural()
    .with_msgid("Book")
    .with_msgid_plural("Books")
    .with_msgstr_plural(vec!["书".to_string(), "书籍".to_string()])
    .build();
```

### Remove untranslated or fuzzy entries and save to another `.po` file

```rust
let mut catalog = po_file::parse(Path::new(&input_file))?;
let mut filtered: usize = 0;
catalog.retain(|message| {
    let keep = message.is_translated() && !message.is_fuzzy();
    if !keep {
        filtered += 1;
    }
    keep
});
po_file::write_to_file(&catalog, Path::new(&output_file))?;
println!("{} untranslated or fuzzy translations removed.", filtered);
```

### Fill in missing translations from some other translation service

```rust
let mut catalog = po_file::parse(Path::new(&input_file))?;
for message in catalog.messages_mut() {
    if !message.is_translated() && message.is_singular() {
        let translated = translate(message.msgid());
        if let Some(msgstr) = message.msgstr_mut() {
            *msgstr = translated;
        }
    }
}
po_file::write_to_file(&catalog, Path::new(&output_file))?;
```

`Catalog::messages()` yields `&Message`, and `Catalog::messages_mut()` yields `&mut Message`.
The returned references only allow modifying message content. Structural changes such as deleting,
detaching, filtering or rekeying messages are performed through `Catalog` methods so the catalog's
internal index always remains consistent:

```rust
use polib::message::MessageKey;

// Delete or detach by key
catalog.delete_message(&MessageKey::singular("Hello"));
let detached = catalog.detach_message(&MessageKey::singular_with_context("Context", "Good"));

// Change the key of a detached message and reinsert it
if let Some(message) = detached {
    let rekeyed = message.rekey(MessageKey::singular_with_context("New Context", "Great"))?;
    catalog.append_or_update(rekeyed);
}

// Keep only translated, non-fuzzy messages
catalog.retain(|message| message.is_translated() && !message.is_fuzzy());

// Change message key fields
catalog.rekey_message(
    &MessageKey::plural("Book", "Books"),
    MessageKey::plural("Books", "Volumes"),
)?;
```

### Write a `.po` file with sorted messages

```rust
let file = std::fs::File::create(&output_file)?;
let mut writer = std::io::BufWriter::new(file);
po_file::write_sort_by(&catalog, &mut writer, |a, b| a.source().cmp(b.source()))?;
```

### Compile a `.po` file to `.mo` format

```rust
mo_file::compile_from_po(Path::new(&input), Path::new(&output))?;
```

## Documentation

Refer to [docs.rs](https://docs.rs/polib).
