// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use std::path::Path;

pub(crate) fn list_profiles(root: &Path) -> Result<(), String> {
    let profiles = crate::profiles::load(root)?;
    if profiles.is_empty() {
        println!(
            "no voice profiles yet; parlo voice record ana.wav --name Ana --transcript \"what it says\" --licence \"recorded by me\" --consent \"I agree\" makes one"
        );
        return Ok(());
    }
    for profile in profiles {
        println!(
            "{} for {}, {:.1} s of reference at {} Hz",
            profile.name, profile.language, profile.seconds, profile.rate
        );
        let cloning = match crate::voice::cloner(&profile.language) {
            Ok(cloner) => format!(
                "cloned through {} {}, {}",
                cloner.engine.name,
                cloner.model.id,
                if cloner.engine.commercial {
                    "commercial use ok"
                } else {
                    "non commercial"
                }
            ),
            Err(reason) => format!("not cloned yet: {reason}"),
        };
        println!("           {cloning}");
    }
    Ok(())
}

pub(crate) fn list(root: &Path) -> Result<(), String> {
    let presets = load(root)?;
    if presets.is_empty() {
        println!("no voice presets yet; parlo voice design \"Warm Ana\" --language pt makes one");
        return Ok(());
    }
    for preset in presets {
        println!(
            "{} for {}, {:.2} speed, {} {}",
            preset.name, preset.language, preset.speed, preset.engine, preset.voice
        );
        println!("           \"{}\"", preset.instruction);
    }
    Ok(())
}
