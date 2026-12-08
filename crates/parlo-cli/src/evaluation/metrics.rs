// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
pub struct Mos {
    pub mean: f64,
    pub half_width: f64,
    pub ratings: usize,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Drift {
    pub lines: usize,
    pub mean_ms: f64,
    pub p95_ms: u64,
    pub max_ms: u64,
}
pub(crate) fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric() && character != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}
pub(crate) fn distance(reference: &[String], hypothesis: &[String]) -> usize {
    let mut previous: Vec<usize> = (0..=hypothesis.len()).collect();
    let mut current = vec![0; hypothesis.len() + 1];
    for (row, word) in reference.iter().enumerate() {
        current[0] = row + 1;
        for (column, other) in hypothesis.iter().enumerate() {
            let substitute = previous[column] + usize::from(word != other);
            current[column + 1] = substitute
                .min(previous[column + 1] + 1)
                .min(current[column] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[hypothesis.len()]
}
pub fn word_error_rate(reference: &str, hypothesis: &str) -> Result<f64, String> {
    let reference = words(reference);
    if reference.is_empty() {
        return Err("a reference line with no words has no word error rate".to_string());
    }
    let hypothesis = words(hypothesis);
    Ok(distance(&reference, &hypothesis) as f64 / reference.len() as f64)
}
pub fn cosine(left: &[f32], right: &[f32]) -> Result<f64, String> {
    if left.is_empty() || left.len() != right.len() {
        return Err(format!(
            "two speaker embeddings of {} and {} values cannot be compared",
            left.len(),
            right.len()
        ));
    }
    let dot: f64 = left
        .iter()
        .zip(right)
        .map(|(a, b)| *a as f64 * *b as f64)
        .sum();
    let left_norm: f64 = left
        .iter()
        .map(|value| (*value as f64).powi(2))
        .sum::<f64>()
        .sqrt();
    let right_norm: f64 = right
        .iter()
        .map(|value| (*value as f64).powi(2))
        .sum::<f64>()
        .sqrt();
    if left_norm == 0.0 || right_norm == 0.0 {
        return Err("a speaker embedding of zeros has no direction".to_string());
    }
    Ok(dot / (left_norm * right_norm))
}
pub fn mos(ratings: &[u8]) -> Result<Mos, String> {
    if ratings.len() < MIN_RATINGS {
        return Err(format!(
            "a listening panel of {} ratings is too small; {MIN_RATINGS} is the minimum",
            ratings.len()
        ));
    }
    if let Some(rating) = ratings
        .iter()
        .copied()
        .find(|rating| !(1..=5).contains(rating))
    {
        return Err(format!("a rating of {rating} is outside the 1 to 5 scale"));
    }
    let count = ratings.len() as f64;
    let mean = ratings.iter().map(|rating| *rating as f64).sum::<f64>() / count;
    let variance = ratings
        .iter()
        .map(|rating| (*rating as f64 - mean).powi(2))
        .sum::<f64>()
        / (count - 1.0);
    Ok(Mos {
        mean,
        half_width: 1.96 * variance.sqrt() / count.sqrt(),
        ratings: ratings.len(),
    })
}
pub fn drift(planned: &[u64], actual: &[u64]) -> Result<Drift, String> {
    if planned.is_empty() || planned.len() != actual.len() {
        return Err(format!(
            "{} planned and {} actual line times cannot be compared",
            planned.len(),
            actual.len()
        ));
    }
    let mut offsets: Vec<u64> = planned
        .iter()
        .zip(actual)
        .map(|(planned, actual)| planned.abs_diff(*actual))
        .collect();
    let mean_ms = offsets.iter().sum::<u64>() as f64 / offsets.len() as f64;
    offsets.sort_unstable();
    let index = ((offsets.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(offsets.len() - 1);
    Ok(Drift {
        lines: offsets.len(),
        mean_ms,
        p95_ms: offsets[index],
        max_ms: *offsets.last().unwrap_or(&0),
    })
}
/// The sentences a run measures. No digits and no abbreviations, because a
/// recogniser spelling out or contracting a number would be counted as an
/// error that has nothing to do with the voice or the ear.
pub(crate) const CORPUS: &[(&str, &[&str])] = &[
    (
        "pt",
        &[
            "Bom dia, esta frase serve para medir a voz que a lê.",
            "O comboio parte às sete e meia da estação do oriente.",
            "A chuva caiu durante toda a tarde sem parar um instante.",
            "Queria duas entradas para o concerto de sábado à noite.",
            "O meu irmão vive numa casa branca perto do rio.",
            "Amanhã levanto-me cedo para apanhar o primeiro autocarro.",
        ],
    ),
    (
        "en",
        &[
            "Good morning, this sentence exists to measure the voice that reads it.",
            "The train leaves at half past seven from the eastern station.",
            "It rained all afternoon without stopping for a single moment.",
            "I would like two tickets for the concert on Saturday night.",
            "My brother lives in a white house near the river.",
            "Tomorrow I get up early to catch the first bus.",
        ],
    ),
    (
        "es",
        &[
            "Buenos días, esta frase sirve para medir la voz que la lee.",
            "El tren sale a las siete y media de la estación del este.",
            "Quería dos entradas para el concierto del sábado por la noche.",
        ],
    ),
    (
        "fr",
        &[
            "Bonjour, cette phrase sert à mesurer la voix qui la lit.",
            "Le train part à sept heures et demie de la gare de l'est.",
            "Je voudrais deux billets pour le concert de samedi soir.",
        ],
    ),
    (
        "de",
        &[
            "Guten Morgen, dieser Satz misst die Stimme, die ihn liest.",
            "Der Zug fährt um halb acht vom Ostbahnhof ab.",
            "Ich möchte zwei Karten für das Konzert am Samstagabend.",
        ],
    ),
    (
        "it",
        &[
            "Buongiorno, questa frase serve a misurare la voce che la legge.",
            "Il treno parte alle sette e mezza dalla stazione est.",
            "Vorrei due biglietti per il concerto di sabato sera.",
        ],
    ),
];
