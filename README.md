# `polib`

[![crates.io](https://img.shields.io/crates/v/polib.svg)](https://crates.io/crates/polib)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
![GitHub Actions](https://github.com/BrettDong/polib/actions/workflows/test.yaml/badge.svg)

A Rust library to read, manipulate, and write GNU gettext translation data in `.po` format, and to
write `.mo` files.

## Basic Concepts

A **Message** represents a translation of a text entry from the source language to a target
language.

A **Catalog** holds a collection of _Messages_ that can be read from or written to a `.po` file, or
written to a `.mo` file.

A **MessageKey** identifies a message by its `msgctxt`, `msgid` and `msgid_plural` fields. Empty
contexts are normalized to `None`.

## Documentation

See [docs.rs/polib](https://docs.rs/polib) for API documentation and runnable examples covering
message builders, catalog operations, `.po` parsing/writing, and `.mo` compilation.

To build and preview the documentation locally:

```bash
cargo doc --no-deps --open
```
