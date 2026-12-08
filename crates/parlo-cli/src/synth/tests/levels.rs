// SPDX-License-Identifier: AGPL-3.0-only

use super::super::*;

#[test]
fn a_quiet_part_and_a_loud_part_end_up_at_the_same_level() {
    let quiet: Vec<u8> = (0..1_600i16)
        .flat_map(|index| {
            let sample: i16 = if index % 2 == 0 { 2_400 } else { -2_400 };
            sample.to_le_bytes()
        })
        .collect();
    let mut loud = quiet.clone();
    for pair in loud.chunks_exact_mut(2) {
        let sample = i16::from_le_bytes([pair[0], pair[1]]) * 5 / 4;
        pair.copy_from_slice(&sample.to_le_bytes());
    }
    let mut first = quiet.clone();
    even_level(&mut first, TARGET_RMS);
    let mut second = loud.clone();
    even_level(&mut second, TARGET_RMS);
    assert_ne!(first, quiet);
    assert_eq!(second, loud, "a part already at the target is left alone");
    let mean = |pcm: &[u8]| {
        pcm.chunks_exact(2)
            .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])).abs())
            .sum::<f32>()
            / (pcm.len() / 2) as f32
    };
    assert!((mean(&first) - mean(&second)).abs() < 40.0);
}

#[test]
fn a_silent_part_is_left_alone() {
    let mut silence = vec![0u8; 200];
    even_level(&mut silence, TARGET_RMS);
    assert!(silence.iter().all(|byte| *byte == 0));
}

#[test]
fn a_lower_emotion_reads_softer_and_a_higher_one_reads_louder() {
    let level = |emotion: Option<f32>| target_level(emotion);
    assert!(level(Some(0.2)) < level(None));
    assert!(level(None) < level(Some(2.0)));
    let mean = |emotion: Option<f32>| {
        let mut pcm: Vec<u8> = (0..1_600i16)
            .flat_map(|index| {
                let sample: i16 = if index % 2 == 0 { 2_400 } else { -2_400 };
                sample.to_le_bytes()
            })
            .collect();
        even_level(&mut pcm, level(emotion));
        pcm.chunks_exact(2)
            .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])).abs())
            .sum::<f32>()
            / 800.0
    };
    assert!(mean(Some(0.2)) < mean(Some(1.0)));
    assert!(mean(Some(1.0)) < mean(Some(2.0)));
}
