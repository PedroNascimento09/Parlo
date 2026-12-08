// SPDX-License-Identifier: AGPL-3.0-only

#[cfg(test)]
pub const ENGINE_VOICES: [&str; 19] = [
    "pt", "en", "es", "fr", "de", "it", "nl", "ru", "pl", "sv", "cs", "da", "fi", "el", "ro", "hu",
    "tr", "uk", "ca",
];

/// Which part of a reference recording a cloning engine is given: the busiest
/// stretch, or the start of what was recorded. Engines differ, and so does what
/// they are handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefWindow {
    Best,
    Head,
}

impl RefWindow {
    pub fn id(self) -> &'static str {
        match self {
            RefWindow::Best => "best-window",
            RefWindow::Head => "head",
        }
    }

    pub fn seconds(self) -> f64 {
        match self {
            RefWindow::Best => 30.0,
            RefWindow::Head => 15.0,
        }
    }
}

pub struct SynthSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub licence: &'static str,
    /// Where the full terms live. A gated engine pins this address in the
    /// acceptance receipt; a commercial engine has nothing to ask.
    pub terms: &'static str,
    pub commercial: bool,
    pub devices: &'static [&'static str],
    pub sidecar: &'static str,
    pub protocol: u8,
    pub voices: &'static [&'static str],
    pub window: RefWindow,
    pub emotion: bool,
    /// The engine builds a voice from words instead of reading with one it
    /// was given, so it declares no voice of its own.
    pub design: bool,
    pub speed: Speed,
    pub tune: Option<Tune>,
    pub default: bool,
}

#[derive(Clone, Copy)]
pub struct Tune {
    pub base: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
}

/// Where the pace of a reading comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speed {
    /// The model takes the factor itself.
    Native,
    /// The model has no pace of its own, so the client changes the rate and
    /// says so in the sample rate it returns.
    Stretched,
    /// The engine reads at one pace only, so a factor is refused by name. No
    /// engine in this build is in this state, and the refusal is written and
    /// tested against it so the next engine that cannot read at a pace has an
    /// answer ready instead of an ignored field.
    #[allow(dead_code)]
    Unsupported,
}

impl Speed {
    pub fn accepts(self) -> bool {
        !matches!(self, Speed::Unsupported)
    }
}
