// SPDX-License-Identifier: AGPL-3.0-only
use std::io::BufRead;

pub(crate) const LATEST: &str =
    "https://api.github.com/repos/PedroNascimento09/Parlo/releases/latest";
pub(crate) const RELEASES: &str =
    "https://api.github.com/repos/PedroNascimento09/Parlo/releases?per_page=30";
pub const CHANNELS: [&str; 2] = ["stable", "beta"];

mod channel;
mod install;
mod names;
mod net;
mod progress;
mod release;
mod replace;
mod version;

#[cfg(test)]
mod tests;

pub(crate) use channel::*;
pub(crate) use install::*;
pub(crate) use names::*;
pub(crate) use net::*;
pub(crate) use progress::*;
pub(crate) use release::*;
pub(crate) use replace::*;
pub(crate) use version::*;
