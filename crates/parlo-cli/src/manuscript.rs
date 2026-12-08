// SPDX-License-Identifier: AGPL-3.0-only
//! A manuscript a person already has: text and Markdown as they are, and the two
//! containers a book arrives in, an EPUB and a text PDF. The EPUB is a zip whose
//! pages are XHTML, read in the order its package lists them, so a spine that
//! differs from the archive order still reads in the book's order. The PDF is the
//! text its pages draw. A scan carries no text to read, and that is refused by
//! name instead of being guessed at.

mod archive;
mod epub;
mod html;
mod pdf;
#[cfg(test)]
mod tests;
pub(crate) use archive::*;
pub(crate) use epub::*;
pub(crate) use html::*;
pub(crate) use pdf::*;
