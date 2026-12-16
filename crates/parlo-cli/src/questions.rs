// SPDX-License-Identifier: AGPL-3.0-only
use crate::ask::fold;
use crate::meeting::{Meeting, Segment};
use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
pub struct Question {
    pub at_ms: u64,
    pub speaker: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual: Option<usize>,
}

const STARTS: &[&str] = &[
    "what ",
    "why ",
    "how ",
    "when ",
    "where ",
    "who ",
    "whom ",
    "whose ",
    "which ",
    "can ",
    "could ",
    "should ",
    "would ",
    "will ",
    "do ",
    "does ",
    "did ",
    "is ",
    "are ",
    "was ",
    "were ",
    "have ",
    "has ",
    "o que ",
    "quem ",
    "qual ",
    "quais ",
    "quando ",
    "onde ",
    "como ",
    "porque ",
    "por que ",
    "sera ",
    "podemos ",
    "podes ",
    "consegues ",
    "consegue ",
    "sabes ",
    "sabe ",
    "queres ",
    "quer ",
    "precisas ",
    "precisa ",
    "tens ",
];

pub fn for_meeting(meeting: &Meeting) -> Vec<Question> {
    let mut found: Vec<Question> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for segment in &meeting.segments {
        if segment.speaker == "Note" {
            continue;
        }
        let text = segment.text.trim();
        if !is_question(text) {
            continue;
        }
        let key = fold(text)
            .trim_matches(|character: char| !character.is_alphanumeric())
            .to_string();
        if key.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        found.push(question_of(segment));
    }
    for (index, item) in meeting.manual.iter().enumerate() {
        if item.kind == crate::meeting::ManualKind::Question {
            found.push(Question {
                at_ms: 0,
                speaker: "You".to_string(),
                text: item.text.clone(),
                manual: Some(index),
            });
        }
    }
    found
}

fn question_of(segment: &Segment) -> Question {
    Question {
        at_ms: segment.at_ms,
        speaker: segment.spoken_by().to_string(),
        text: segment.text.trim().to_string(),
        manual: None,
    }
}

fn is_question(text: &str) -> bool {
    if text.contains('?') || text.contains('¿') {
        return true;
    }
    if text.ends_with('.') || text.ends_with('!') || text.ends_with('。') {
        return false;
    }
    let folded = fold(text);
    let clean = folded.trim_start();
    STARTS.iter().any(|start| clean.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meeting(lines: &[(u64, &str, &str)]) -> Meeting {
        Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: lines
                .iter()
                .map(|(at_ms, speaker, text)| Segment {
                    at_ms: *at_ms,
                    speaker: speaker.to_string(),
                    text: text.to_string(),
                    name: None,
                })
                .collect(),
        }
    }

    #[test]
    fn a_question_with_a_mark_is_kept() {
        let found = for_meeting(&meeting(&[(4_000, "Ana", "Who owns the pricing page?")]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].speaker, "Ana");
        assert_eq!(found[0].at_ms, 4_000);
    }

    #[test]
    fn a_question_word_without_a_mark_is_read_too() {
        let found = for_meeting(&meeting(&[
            (0, "Ana", "Quem fica com o relatório"),
            (3_000, "Rui", "O que decidimos sobre o preço"),
        ]));
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn a_statement_is_not_a_question() {
        let found = for_meeting(&meeting(&[
            (0, "Ana", "What we need is a price."),
            (3_000, "Rui", "The launch moves to Thursday."),
        ]));
        assert!(found.is_empty());
    }

    #[test]
    fn notes_and_repeated_questions_are_left_out() {
        let found = for_meeting(&meeting(&[
            (0, "Note", "Ask about the price?"),
            (1_000, "Ana", "Is the price final?"),
            (2_000, "Rui", "Is the price final?"),
        ]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].speaker, "Ana");
    }

    #[test]
    fn an_added_question_joins_the_list() {
        let mut item = meeting(&[]);
        item.add_manual(crate::meeting::ManualKind::Question, "Who signs off?")
            .unwrap();
        let found = for_meeting(&item);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].speaker, "You");
        assert_eq!(found[0].manual, Some(0));
    }
}
