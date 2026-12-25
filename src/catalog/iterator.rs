//! Iterators over a Catalog.

use crate::catalog::Catalog;
use crate::message::Message;
use std::iter::FusedIterator;

/// An immutable iterator over live messages in a catalog.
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

/// A mutable iterator over live messages in a catalog.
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
    type Item = &'a mut Message;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.inner.by_ref() {
            if let Some(message) = slot.as_mut() {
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

impl DoubleEndedIterator for IterMut<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(slot) = self.inner.next_back() {
            if let Some(message) = slot.as_mut() {
                self.remaining -= 1;
                return Some(message);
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
