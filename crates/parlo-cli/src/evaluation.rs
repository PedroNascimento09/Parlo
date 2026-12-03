use std::fs;

pub(crate) const MIN_RATINGS: usize = 5;

#[derive(Debug, Clone, PartialEq)]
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

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric() && character != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn distance(reference: &[String], hypothesis: &[String]) -> usize {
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

pub(crate) fn command(args: &[String]) -> Result<(), String> {
    let mut run = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--run" => {
                run = Some(args.get(index + 1).ok_or("--run needs a file")?.to_string());
                index += 2;
            }
            other => return Err(format!("unknown option: {other}")),
        }
    }
    let run = run.ok_or("usage: parlo eval --run FILE")?;
    let text = fs::read_to_string(&run).map_err(|error| format!("cannot read {run}: {error}"))?;
    let document: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{run} is not json: {error}"))?;
    print!("{}", report(&document));
    Ok(())
}

fn report(run: &serde_json::Value) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "parlo eval, corpus {}\n",
        run["corpus"].as_str().unwrap_or("unspecified")
    ));
    out.push_str(&format!(
        "conditions  {}\n",
        run["conditions"].as_str().unwrap_or("not written down")
    ));
    out.push_str("recognisers\n");
    let mut rows = 0;
    for entry in run["recognisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        match (entry["reference"].as_str(), entry["hypothesis"].as_str()) {
            (Some(reference), Some(hypothesis)) => match word_error_rate(reference, hypothesis) {
                Ok(rate) => {
                    out.push_str(&format!("  {id:<16} WER {rate:.3}\n"));
                    rows += 1;
                }
                Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
            },
            _ => out.push_str(&format!("  {id:<16} not measured\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("clones\n");
    let mut rows = 0;
    for entry in run["clones"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let left: Vec<f32> = entry["reference_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        let right: Vec<f32> = entry["cloned_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        match cosine(&left, &right) {
            Ok(value) => {
                out.push_str(&format!("  {id:<16} cosine {value:.3}\n"));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("synthesisers\n");
    let mut rows = 0;
    for entry in run["synthesisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let ratings: Vec<u8> = entry["ratings"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_u64().map(|rating| rating as u8))
                    .collect()
            })
            .unwrap_or_default();
        match mos(&ratings) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} proxy {:.2} plus or minus {:.2} from {} ratings\n",
                    value.mean, value.half_width, value.ratings
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("dubs\n");
    let mut rows = 0;
    for entry in run["dubs"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let planned: Vec<u64> = entry["planned_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        let actual: Vec<u64> = entry["actual_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        match drift(&planned, &actual) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} drift mean {:.0} ms, p95 {} ms, max {} ms over {} lines\n",
                    value.mean_ms, value.p95_ms, value.max_ms, value.lines
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_error_rate_counts_edits_over_reference_words() {
        assert_eq!(word_error_rate("Bom dia", "Bom dia").unwrap(), 0.0);
        assert_eq!(word_error_rate("a b c d", "a x c d").unwrap(), 0.25);
        assert_eq!(word_error_rate("a b c d", "a b c").unwrap(), 0.25);
        assert_eq!(word_error_rate("a b c d", "a b c d e").unwrap(), 0.25);
        assert_eq!(
            word_error_rate("", "a").unwrap_err(),
            "a reference line with no words has no word error rate"
        );
    }

    #[test]
    fn the_cosine_compares_two_speaker_embeddings() {
        assert_eq!(cosine(&[1.0, 0.0], &[2.0, 0.0]).unwrap(), 1.0);
        assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]).unwrap(), 0.0);
        assert!(cosine(&[1.0, 0.0], &[-1.0, 0.0]).unwrap() < 0.0);
        assert!(cosine(&[1.0], &[1.0, 0.0]).is_err());
        assert!(cosine(&[0.0, 0.0], &[1.0, 0.0]).is_err());
    }

    #[test]
    fn the_mos_proxy_needs_a_panel_and_reports_its_interval() {
        let value = mos(&[4, 4, 4, 4, 4]).unwrap();
        assert_eq!(value.mean, 4.0);
        assert_eq!(value.half_width, 0.0);
        assert!(mos(&[4, 4, 4, 4]).is_err());
        assert!(mos(&[0, 4, 4, 4, 4]).is_err());
    }

    #[test]
    fn drift_is_the_distance_between_planned_and_played_offsets() {
        let value = drift(&[1000, 2000, 3000], &[1010, 1990, 3060]).unwrap();
        assert_eq!(value.lines, 3);
        assert_eq!(value.max_ms, 60);
        assert!((value.mean_ms - 26.666).abs() < 0.01);
        assert!(drift(&[1000], &[]).is_err());
    }

    #[test]
    fn a_run_without_measurements_publishes_not_measured() {
        let text = report(&serde_json::json!({"corpus": "v1"}));
        assert_eq!(text.matches("not measured").count(), 4);
        assert!(text.contains("conditions  not written down"));
    }

    #[test]
    fn a_run_with_measurements_prints_them_beside_the_corpus() {
        let text = report(&serde_json::json!({
            "corpus": "v1",
            "conditions": "one speaker, 16 kHz, this machine",
            "recognisers": [{"id": "parakeet", "reference": "a b", "hypothesis": "a b"}],
            "clones": [{"id": "voice", "reference_embedding": [1.0, 0.0], "cloned_embedding": [1.0, 0.0]}],
            "synthesisers": [{"id": "piper", "ratings": [4, 5, 4, 5, 4]}],
            "dubs": [{"id": "ep", "planned_ms": [1000], "actual_ms": [1004]}],
        }));
        assert!(text.contains("corpus v1"));
        assert!(text.contains("conditions  one speaker, 16 kHz, this machine"));
        assert!(text.contains("WER 0.000"));
        assert!(text.contains("cosine 1.000"));
        assert!(text.contains("from 5 ratings"));
        assert!(text.contains("max 4 ms over 1 lines"));
    }
}
