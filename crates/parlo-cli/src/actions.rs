// SPDX-License-Identifier: AGPL-3.0-only
use crate::meeting::{ManualKind, Meeting, Segment};
use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
pub struct Action {
    pub at_ms: u64,
    pub speaker: String,
    pub owner: String,
    pub due: Option<String>,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual: Option<usize>,
    pub done: bool,
}

const MARKS: &[&str] = &[
    "vou ",
    "vamos ",
    "fico de",
    "fica de",
    "ficou de",
    "trato ",
    "trata ",
    "trato de",
    "envio ",
    "envia ",
    "mando ",
    "manda ",
    "preparo ",
    "prepara ",
    "reviso ",
    "revisa ",
    "confirmo ",
    "confirma ",
    "partilho ",
    "partilha ",
    "compartilho ",
    "compartilha ",
    "atualizo ",
    "atualiza ",
    "escrevo ",
    "escreve ",
    "marco ",
    "marca ",
    "ligo ",
    "liga ",
    "vai enviar",
    "vai mandar",
    "vai preparar",
    "vai rever",
    "vai marcar",
    "vai falar",
    "vai ligar",
    "vai tratar",
    "vai atualizar",
    "vai confirmar",
    "vai partilhar",
    "vai compartilhar",
    "vai criar",
    "vai escrever",
    "temos de ",
    "temos que ",
    "precisamos de ",
    "preciso de ",
    "i will",
    "i'll",
    "will send",
    "will share",
    "will check",
    "will book",
    "will update",
    "will prepare",
    "will review",
    "will call",
    "will fix",
    "will write",
    "will confirm",
    "will talk",
    "will follow up",
    "is going to",
    "are going to",
    "needs to",
    "need to",
    "let's ",
    "we should",
    "follow up",
    "send the",
    "share the",
    "update the",
    "check the",
    "book the",
    "prepare the",
    "review the",
    "take care of",
    "action item",
];

const NEGATIONS: &[&str] = &[
    "nao vou",
    "nao vamos",
    "nao envio",
    "nao mando",
    "nao trato",
    "nao preparo",
    "nao fico de",
    "nao ficou de",
    "not going to",
    "won't",
    "will not",
    "don't need to",
    "do not need to",
    "doesn't need to",
    "does not need to",
    "need not",
];

const DUES: &[(&str, &str)] = &[
    ("depois de amanha", "depois de amanhã"),
    ("amanha", "amanhã"),
    ("hoje", "hoje"),
    ("semana que vem", "semana que vem"),
    ("proxima semana", "próxima semana"),
    ("fim de semana", "fim de semana"),
    ("fim do mes", "fim do mês"),
    ("esta semana", "esta semana"),
    ("segunda", "segunda"),
    ("terca", "terça"),
    ("quarta", "quarta"),
    ("quinta", "quinta"),
    ("sexta", "sexta"),
    ("sabado", "sábado"),
    ("domingo", "domingo"),
    ("next week", "next week"),
    ("this week", "this week"),
    ("tomorrow", "tomorrow"),
    ("today", "today"),
    ("end of day", "end of day"),
    ("friday", "friday"),
    ("monday", "monday"),
    ("tuesday", "tuesday"),
    ("wednesday", "wednesday"),
    ("thursday", "thursday"),
];

pub fn for_meeting(meeting: &Meeting) -> Vec<Action> {
    let mut found: Vec<Action> = Vec::new();
    for segment in &meeting.segments {
        let folded = fold(&segment.text);
        if NEGATIONS.iter().any(|mark| folded.contains(mark)) {
            continue;
        }
        let Some(at) = first_mark(&folded) else {
            continue;
        };
        if found.iter().any(|action| action.text == segment.text) {
            continue;
        }
        found.push(Action {
            at_ms: segment.at_ms,
            speaker: segment.spoken_by().to_string(),
            owner: owner_of(&segment.text, at, meeting, segment),
            due: due_of(&folded),
            text: segment.text.clone(),
            manual: None,
            done: meeting.done.contains(&segment.at_ms),
        });
    }
    for (index, item) in meeting.manual.iter().enumerate() {
        if item.kind == ManualKind::Task {
            found.push(Action {
                at_ms: 0,
                speaker: "You".to_string(),
                owner: "You".to_string(),
                due: None,
                text: item.text.clone(),
                manual: Some(index),
                done: item.done,
            });
        }
    }
    found
}

fn first_mark(folded: &str) -> Option<usize> {
    let mut best: Option<usize> = None;
    for mark in MARKS {
        if let Some(position) = folded.find(mark) {
            let after_word = folded[..position]
                .chars()
                .next_back()
                .map(|character| !character.is_alphanumeric())
                .unwrap_or(true);
            if !after_word {
                continue;
            }
            let characters = folded[..position].chars().count();
            if best.map(|seen| characters < seen).unwrap_or(true) {
                best = Some(characters);
            }
        }
    }
    best
}

fn owner_of(text: &str, at: usize, meeting: &Meeting, segment: &Segment) -> String {
    let prefix: String = text.chars().take(at).collect();
    let folded = fold(&prefix);
    let mut best: Option<(usize, String)> = None;
    for speaker in meeting.speakers() {
        if let Some(position) = folded.rfind(&fold(&speaker)) {
            if best
                .as_ref()
                .map(|(seen, _)| position > *seen)
                .unwrap_or(true)
            {
                best = Some((position, speaker));
            }
        }
    }
    if let Some((position, name)) = best {
        if position + 40 >= folded.len() {
            return name;
        }
    }
    if let Some(word) = capitalised(&prefix) {
        return word;
    }
    segment.spoken_by().to_string()
}

fn capitalised(prefix: &str) -> Option<String> {
    let word = prefix.split_whitespace().last()?;
    let clean: String = word
        .chars()
        .filter(|character| character.is_alphanumeric())
        .collect();
    if clean.chars().count() < 2 {
        return None;
    }
    let first = clean.chars().next()?;
    let refused = [
        "eu",
        "i",
        "o",
        "a",
        "os",
        "as",
        "nos",
        "we",
        "the",
        "and",
        "but",
        "so",
        "sim",
        "nao",
        "não",
        "yes",
        "no",
        "ok",
        "okay",
        "sure",
        "agreed",
        "great",
        "good",
        "perfect",
        "nice",
        "correct",
        "exactly",
        "claro",
        "certo",
        "ótimo",
        "otimo",
        "perfeito",
        "concordo",
        "combinado",
        "pronto",
        "bom",
        "boa",
        "então",
        "entao",
        "we",
        "vamos",
        "let",
        "let's",
        "you",
        "tu",
        "voce",
        "você",
        "they",
        "eles",
        "elas",
        "he",
        "she",
        "ele",
        "ela",
        "it",
        "isto",
        "isso",
        "this",
        "that",
        "these",
        "those",
        "team",
        "everyone",
        "someone",
        "should",
        "must",
        "need",
        "needs",
    ];
    if first.is_uppercase() && !refused.iter().any(|stop| clean.eq_ignore_ascii_case(stop)) {
        return Some(clean);
    }
    None
}

fn due_of(folded: &str) -> Option<String> {
    if let Some(rest) = folded.split("ate dia ").nth(1) {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            return Some(format!("até dia {digits}"));
        }
    }
    if let Some(rest) = folded.split("by the ").nth(1) {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            let tail = &rest[digits.len()..];
            let suffix = ["st", "nd", "rd", "th"]
                .iter()
                .find(|suffix| tail.starts_with(**suffix))
                .copied()
                .unwrap_or("");
            return Some(format!("by the {digits}{suffix}"));
        }
    }
    DUES.iter()
        .find(|(when, _)| folded.contains(when))
        .map(|(_, display)| (*display).to_string())
}

fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for character in text.chars() {
        let plain = match character {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            other => other,
        };
        for lower in plain.to_lowercase() {
            folded.push(lower);
        }
    }
    folded
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meeting(lines: &[(u64, &str, &str)]) -> Meeting {
        Meeting {
            id: "m1".to_string(),
            title: "Product Sync".to_string(),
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
    fn a_promise_from_the_speaker_names_its_due_date() {
        let actions = for_meeting(&meeting(&[(
            3_000,
            "Miguel",
            "Eu envio o relatório amanhã.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Miguel");
        assert_eq!(actions[0].due, Some("amanhã".to_string()));
        assert_eq!(actions[0].at_ms, 3_000);
    }

    #[test]
    fn a_promise_about_someone_else_names_that_person() {
        let actions = for_meeting(&meeting(&[(
            1_000,
            "Jorge",
            "A Maria fica de preparar a proposta até sexta.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Maria");
        assert_eq!(actions[0].due, Some("sexta".to_string()));
    }

    #[test]
    fn a_named_speaker_becomes_the_owner() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "O João envia o contrato até dia 5.",
        )]));
        assert_eq!(actions[0].owner, "João");
        assert_eq!(actions[0].due, Some("até dia 5".to_string()));
    }

    #[test]
    fn a_denial_is_not_a_promise() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "Não vou enviar nada esta semana.",
        )]));
        assert!(actions.is_empty());
    }

    #[test]
    fn an_agreement_is_not_the_owner() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "Yes, I will review the page before Friday.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Miguel");
    }

    #[test]
    fn english_promises_are_read_too() {
        let actions = for_meeting(&meeting(&[(0, "Miguel", "I'll send the deck tomorrow.")]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Miguel");
        assert_eq!(actions[0].due, Some("tomorrow".to_string()));
    }

    #[test]
    fn a_promise_without_a_date_says_so() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "Eu trato disso depois do almoço.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].due, None);
    }

    #[test]
    fn a_plain_statement_is_not_an_action() {
        let actions = for_meeting(&meeting(&[(0, "Miguel", "O ecrã inicial está pronto.")]));
        assert!(actions.is_empty());
    }

    #[test]
    fn the_same_sentence_is_kept_once() {
        let actions = for_meeting(&meeting(&[
            (0, "Miguel", "Eu envio amanhã."),
            (1_000, "Miguel", "Eu envio amanhã."),
        ]));
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn actions_keep_the_order_of_the_meeting() {
        let actions = for_meeting(&meeting(&[
            (0, "Miguel", "Eu envio amanhã."),
            (5_000, "Jorge", "Eu reviso o texto na segunda."),
        ]));
        assert_eq!(actions.len(), 2);
        assert!(actions[0].at_ms < actions[1].at_ms);
        assert_eq!(actions[1].owner, "Jorge");
    }

    #[test]
    fn we_is_not_the_owner_of_a_promise() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "We will send the deck on Friday.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Miguel");
        assert_eq!(actions[0].due, Some("friday".to_string()));
    }

    #[test]
    fn a_named_person_before_a_future_verb_is_the_owner() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Jorge",
            "A Ana vai enviar o convite amanhã.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Ana");
        assert_eq!(actions[0].due, Some("amanhã".to_string()));
    }

    #[test]
    fn a_shared_commitment_is_an_action_and_a_refusal_is_not() {
        let actions = for_meeting(&meeting(&[
            (0, "Miguel", "Temos de marcar a reunião até dia 10."),
            (1_000, "Jorge", "I don't need to send anything."),
        ]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].owner, "Miguel");
        assert_eq!(actions[0].due, Some("até dia 10".to_string()));
    }

    #[test]
    fn added_tasks_join_the_actions_with_their_state() {
        let mut meeting = meeting(&[(0, "Miguel", "Eu envio amanhã.")]);
        meeting
            .add_manual(ManualKind::Task, "Book the room")
            .unwrap();
        meeting.set_manual_done(ManualKind::Task, 0, true).unwrap();
        let actions = for_meeting(&meeting);
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[1].manual, Some(0));
        assert!(actions[1].done);
        assert_eq!(actions[1].owner, "You");
    }

    #[test]
    fn an_english_deadline_keeps_its_suffix() {
        let actions = for_meeting(&meeting(&[(
            0,
            "Miguel",
            "Let's update the page by the 10th.",
        )]));
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].due, Some("by the 10th".to_string()));
    }
}
