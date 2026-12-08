// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The hashes the build ships with: every file a manifest pins, with the bytes
/// it must have. It is generated from `catalog/manifests` by
/// `scripts/catalog_hashes.py`, so a release and the weights it accepts move
/// together and no network answer can widen it. A name may be pinned more than
/// once, because two publishers can ship a file with the same name.
const PINNED: &str = include_str!("../../../../catalog/hashes.json");

pub struct Pin {
    pub sha256: String,
    pub bytes: u64,
    pub manifest: String,
}

type Pins = BTreeMap<String, Vec<Pin>>;

fn parse(text: &str) -> Pins {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Default::default();
    };
    let mut map: Pins = Default::default();
    let Some(files) = value.get("files").and_then(|files| files.as_object()) else {
        return map;
    };
    for (name, entries) in files {
        let Some(entries) = entries.as_array() else {
            continue;
        };
        let mut pins: Vec<Pin> = Vec::new();
        for entry in entries {
            let sha256 = entry
                .get("sha256")
                .and_then(|hash| hash.as_str())
                .unwrap_or_default();
            let bytes = entry
                .get("bytes")
                .and_then(|bytes| bytes.as_u64())
                .unwrap_or(0);
            if sha256.len() != 64 || bytes == 0 {
                continue;
            }
            pins.push(Pin {
                sha256: sha256.to_string(),
                bytes,
                manifest: entry
                    .get("manifest")
                    .and_then(|id| id.as_str())
                    .unwrap_or_default()
                    .to_string(),
            });
        }
        if !pins.is_empty() {
            map.insert(name.clone(), pins);
        }
    }
    map
}

pub fn pinned() -> Pins {
    parse(PINNED)
}

/// What the catalogue says about the file the installer produced, by the name a
/// manifest gives it. `None` means this build pins nothing under that name, so
/// only the receipt can speak.
pub fn verdict(name: &str, sha256: &str, bytes: u64) -> Option<Result<(), String>> {
    let pins = pinned().remove(name)?;
    if pins
        .iter()
        .any(|pin| pin.sha256 == sha256 && pin.bytes == bytes)
    {
        return Some(Ok(()));
    }
    let said = pins
        .iter()
        .map(|pin| {
            format!(
                "{} in {} says {sha} bytes",
                pin.manifest,
                pin.bytes,
                sha = pin.sha256
            )
        })
        .collect::<Vec<String>>()
        .join("; ");
    Some(Err(format!(
        "{name} is {bytes} bytes with sha256 {sha256}, and the catalogue says otherwise: {said}"
    )))
}

/// A file the catalogue disagrees with is removed, so the next run starts from
/// nothing instead of loading weights nobody vouched for.
pub fn reject(path: &Path, reason: &str) -> String {
    match fs::remove_file(path) {
        Ok(()) => format!("{reason}; it was removed, install it again"),
        Err(error) => format!("{reason}; it could not be removed: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_catalogue_pins_the_weights_this_build_ships() {
        let pins = pinned();
        assert!(pins.len() > 20, "the catalogue names {} files", pins.len());
        for (name, entries) in &pins {
            assert!(!entries.is_empty(), "{name}");
            for pin in entries {
                assert_eq!(pin.sha256.len(), 64, "{name}");
                assert!(
                    pin.sha256
                        .chars()
                        .all(|character| character.is_ascii_hexdigit()),
                    "{name}"
                );
                assert!(pin.bytes > 0, "{name}");
                assert!(!pin.manifest.is_empty(), "{name} names no manifest");
            }
        }
    }

    #[test]
    fn a_pinned_file_is_known_and_an_unpinned_one_is_silent() {
        let (name, entries) = pinned().into_iter().next().expect("a pinned file");
        let pin = &entries[0];
        assert!(verdict(&name, &pin.sha256, pin.bytes)
            .expect("known")
            .is_ok());
        assert!(verdict("a-file-no-manifest-names.onnx", &"0".repeat(64), 1).is_none());
    }

    #[test]
    fn a_digest_or_a_length_that_disagrees_is_refused_and_the_file_goes() {
        let (name, entries) = pinned().into_iter().next().expect("a pinned file");
        let pin = &entries[0];
        assert!(verdict(&name, &"0".repeat(64), pin.bytes)
            .expect("known")
            .is_err());
        assert!(verdict(&name, &pin.sha256, pin.bytes + 1)
            .expect("known")
            .is_err());
        let directory = std::env::temp_dir().join(format!("parlo-catalog-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("weights.onnx");
        fs::write(&file, b"weights nobody vouched for").unwrap();
        let story = reject(&file, "the catalogue disagrees");
        assert!(story.contains("removed"), "{story}");
        assert!(!file.exists(), "the file was left behind");
        let _ = fs::remove_dir_all(&directory);
    }
}
