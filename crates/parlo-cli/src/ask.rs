// SPDX-License-Identifier: AGPL-3.0-only
use crate::meeting::{Meeting, Segment};
use serde::Serialize;

const REFUSAL: &str =
    "I cannot find that in these meetings. I can show the decisions on record or search another meeting.";

#[derive(Debug, PartialEq, Serialize)]
pub struct Citation {
    pub meeting: String,
    pub title: String,
    pub speaker: String,
    pub at_ms: u64,
    pub text: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Answer {
    pub found: bool,
    pub answer: String,
    pub citations: Vec<Citation>,
}

#[derive(Clone, Copy, PartialEq)]
enum Intent {
    Decisions,
    Actions,
    Recap,
    Anything,
}

const STOPWORDS: &str = "a o as os um uma uns umas de da do das dos em no na nos nas por para com que e ou se ao aos à às the of to in on for with what who when where how did does was were is are that this and or about said say say about me my lhe the";

const INTENT_WORDS: &str = "decidido decidida decisao decisoes decision decided combinado combinada agreed responsavel responsaveis responsability tarefa tarefas task tasks action actions pendente pendentes pending aberto abertas open quem who quando when latest ultima ultimo reuniao reunioes meeting meetings ficou ficaram";

const DECISION_MARKS: &[&str] = &[
    "combinad",
    "decidid",
    "decidimos",
    "aprovad",
    "aprovamos",
    "acordad",
    "entao fica",
    "fica para",
    "fica em",
    "ficou decidido",
    "ficou combinado",
    "moves to",
    "moved to",
    "stays at",
    "vamos avancar",
    "avancamos",
    "lancamos",
    "escolhemos",
    "optamos",
    "go with",
    "decision",
    "agreed",
];

const DECISION_BLOCKS: &[&str] = &[
    "talvez",
    "acho que",
    "nao sei",
    "decidimos depois",
    "podiamos",
    "poderiamos",
    "preferia",
    "maybe",
    "perhaps",
    "not sure",
    "might ",
    "could ",
    "if we",
    "not decided",
    "nao decidido",
];

const ACTION_MARKS: &[&str] = &[
    "vou ",
    "vamos ",
    "ficou de",
    "fica de",
    "trato",
    "trata",
    "envio ",
    "envia ",
    "mando ",
    "manda ",
    "preparo ",
    "prepara ",
    "reviso ",
    "revisa ",
    "vai enviar",
    "vai mandar",
    "vai preparar",
    "vai rever",
    "vai marcar",
    "vai ligar",
    "temos de ",
    "temos que ",
    "precisamos de ",
    "preciso de ",
    "responsavel",
    "ate ",
    "amanha",
    "action item",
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
    "will follow up",
    "is going to",
    "needs to",
    "need to",
    "follow up",
];

pub const ASK_SYSTEM: &str = "You answer one question about one or more meeting transcripts. Answer in one or two short sentences, only from the transcripts, and in the same language as the question. Name the person, and the meeting when there is more than one, when the transcript names them. If the transcripts do not answer the question, say that you cannot find it there. Never invent a name, a date or a decision.";

const PROMPT_MEETINGS: usize = 4;
const PROMPT_PER_MEETING: usize = 5_000;
const PROMPT_TOTAL: usize = 12_000;

fn clip_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut clipped: String = text.chars().take(limit).collect();
    clipped.push_str("...");
    clipped
}

fn prompt_context(meetings: &[Meeting]) -> String {
    let mut context = String::new();
    for meeting in meetings.iter().take(PROMPT_MEETINGS) {
        let used = context.chars().count();
        if used + 400 >= PROMPT_TOTAL {
            break;
        }
        let full = crate::summary::prompt(&meeting.title, &meeting.segments);
        let room = (PROMPT_TOTAL - used).min(PROMPT_PER_MEETING);
        context.push_str(&clip_chars(&full, room));
        context.push_str("\n\n");
    }
    context
}

pub fn grounded(
    question: &str,
    meetings: &[Meeting],
    model: &str,
    ask_model: impl Fn(&str) -> Result<String, String>,
) -> serde_json::Value {
    let rules = ask(question, meetings);
    let mut value = serde_json::json!({
        "found": rules.found,
        "answer": rules.answer,
        "citations": rules.citations,
        "by": "transcript",
        "model": "",
        "note": "",
    });
    if meetings.is_empty() {
        return value;
    }
    let prompt = format!(
        "Question: {}\n\nTranscripts:\n{}",
        question.trim(),
        prompt_context(meetings)
    );
    match ask_model(&prompt) {
        Ok(text) if !text.trim().is_empty() && refuses(&text) => {
            value["note"] = serde_json::json!(
                "The local model did not find an answer, so this comes from the transcript."
            );
        }
        Ok(text) if !text.trim().is_empty() => {
            value["answer"] = serde_json::json!(text.trim());
            value["found"] = serde_json::json!(true);
            value["by"] = serde_json::json!("local");
            value["model"] = serde_json::json!(model);
        }
        Ok(_) => {
            value["note"] = serde_json::json!(
                "The local model gave no words, so this answer comes from the transcript."
            );
        }
        Err(error) => {
            value["note"] = serde_json::json!(error);
        }
    }
    value
}

pub fn ask(question: &str, meetings: &[Meeting]) -> Answer {
    let folded = fold(question);
    let keywords = content_words(&folded);
    let intent = intent_of(&folded);
    let mut hits: Vec<(i32, &Meeting, &Segment)> = Vec::new();
    for meeting in meetings {
        let speaker = speaker_in(&folded, meeting);
        for segment in &meeting.segments {
            if let Some(name) = &speaker {
                if fold(segment.spoken_by()) != fold(name) {
                    continue;
                }
            }
            let score = score(segment, &keywords, intent, speaker.as_deref());
            if score > 0 {
                hits.push((score, meeting, segment));
            }
        }
    }
    hits.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.2.at_ms.cmp(&right.2.at_ms))
    });
    let mut citations: Vec<Citation> = Vec::new();
    for (_, meeting, segment) in hits {
        if citations.len() == 3 {
            break;
        }
        if citations.iter().any(|citation| {
            citation.meeting == meeting.id
                && citation.at_ms == segment.at_ms
                && citation.text == segment.text
        }) {
            continue;
        }
        citations.push(Citation {
            meeting: meeting.id.clone(),
            title: meeting.title.clone(),
            speaker: segment.spoken_by().to_string(),
            at_ms: segment.at_ms,
            text: segment.text.clone(),
        });
    }
    if citations.is_empty() {
        return Answer {
            found: false,
            answer: REFUSAL.to_string(),
            citations,
        };
    }
    citations.sort_by_key(|citation| citation.at_ms);
    let quoted: Vec<String> = citations
        .iter()
        .map(|citation| {
            format!(
                "{} at {}: \"{}\"",
                citation.speaker,
                clock(citation.at_ms),
                citation.text
            )
        })
        .collect();
    let lead = match intent {
        Intent::Decisions => "The transcript closes this, in these words.",
        Intent::Actions => "The transcript names this, in these words.",
        Intent::Recap => "The transcript covers this, in these words.",
        Intent::Anything => "The transcript says this.",
    };
    Answer {
        found: true,
        answer: format!("{lead} {}", quoted.join(" ")),
        citations,
    }
}

pub(crate) fn fold(text: &str) -> String {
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

fn tokenize(text: &str) -> Vec<String> {
    fold(text)
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn content_words(folded: &str) -> Vec<String> {
    tokenize(folded)
        .into_iter()
        .filter(|word| word.chars().count() >= 3)
        .filter(|word| !STOPWORDS.split(' ').any(|stop| stop == word))
        .filter(|word| !INTENT_WORDS.split(' ').any(|stop| stop == word))
        .collect()
}

fn intent_of(folded: &str) -> Intent {
    let next_steps = folded.contains("next step")
        || folded.contains("next action")
        || folded.contains("proximos passos")
        || folded.contains("proximo passo");
    let decided = folded.contains("decid") || folded.contains("decision");
    if folded.contains("catch up") || (decided && next_steps) {
        return Intent::Recap;
    }
    if DECISION_MARKS.iter().any(|mark| folded.contains(mark))
        || ["decisao", "decision", "decidid", "decidido"]
            .iter()
            .any(|word| folded.contains(word))
    {
        return Intent::Decisions;
    }
    if ["respons", "tarefa", "pendent", "action", "quem", "who"]
        .iter()
        .any(|word| folded.contains(word))
    {
        return Intent::Actions;
    }
    Intent::Anything
}

fn refuses(text: &str) -> bool {
    let folded = fold(text);
    [
        "cannot find",
        "can't find",
        "cant find",
        "not in the transcript",
        "does not say",
        "doesn't say",
        "don't know",
        "do not know",
        "no information",
        "nao encontrei",
        "nao consigo encontrar",
        "nao diz",
        "nao menciona",
        "nao aparece",
        "nao esta na transcricao",
        "nao ha informacao",
    ]
    .iter()
    .any(|mark| folded.contains(mark))
}

fn closes(text: &str) -> bool {
    DECISION_MARKS.iter().any(|mark| text.contains(mark))
        && !DECISION_BLOCKS.iter().any(|block| text.contains(block))
}

fn promises(text: &str) -> bool {
    ACTION_MARKS.iter().any(|mark| text.contains(mark))
}

fn speaker_in(folded: &str, meeting: &Meeting) -> Option<String> {
    let asked = tokenize(folded);
    meeting.speakers().into_iter().find(|speaker| {
        let name = tokenize(speaker);
        !name.is_empty() && name.iter().all(|word| asked.contains(word))
    })
}

fn score(segment: &Segment, keywords: &[String], intent: Intent, speaker: Option<&str>) -> i32 {
    let text = fold(&segment.text);
    let hits = keywords
        .iter()
        .filter(|word| text.contains(word.as_str()))
        .count() as i32;
    let named = speaker
        .map(|name| fold(segment.spoken_by()) == fold(name))
        .unwrap_or(false);
    let marker = match intent {
        Intent::Decisions => closes(&text),
        Intent::Actions => promises(&text),
        Intent::Recap => closes(&text) || promises(&text),
        Intent::Anything => false,
    };
    let marker_only = keywords.is_empty() || intent == Intent::Recap;
    if hits == 0 && !named && !(marker_only && marker) {
        return 0;
    }
    let mut value = hits * 2;
    if named {
        value += 4;
    }
    if marker {
        value += 3;
    }
    value
}

fn clock(at_ms: u64) -> String {
    format!("{}:{:02}", at_ms / 60_000, (at_ms / 1_000) % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meeting(id: &str, title: &str, lines: &[(u64, &str, &str)]) -> Meeting {
        Meeting {
            id: id.to_string(),
            title: title.to_string(),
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
    fn a_closed_decision_comes_back_with_its_line() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[
                (0, "Miguel", "Acho que podíamos lançar sexta-feira."),
                (5_000, "Jorge", "Então fica combinado: sexta-feira."),
            ],
        )];
        let answer = ask("O que ficou decidido?", &meetings);
        assert!(answer.found);
        assert_eq!(answer.citations.len(), 1);
        assert_eq!(answer.citations[0].speaker, "Jorge");
        assert!(answer.answer.contains("combinado"));
    }

    #[test]
    fn a_catch_up_lists_the_decision_and_the_task() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[
                (0, "Miguel", "Então fica combinado: sexta-feira."),
                (4_000, "Ana", "Eu envio o deck amanhã."),
            ],
        )];
        let answer = ask(
            "Catch up: what was decided and what are the next steps?",
            &meetings,
        );
        assert!(answer.found);
        assert_eq!(answer.citations.len(), 2);
        assert!(answer.answer.contains("combinado"));
        assert!(answer.answer.contains("envio"));
        let live = ask("decisions and next steps", &meetings);
        assert!(live.found);
        assert_eq!(live.citations.len(), 2);
    }

    #[test]
    fn a_memory_question_gives_every_meeting_to_the_model() {
        let meetings = vec![
            meeting("m1", "Março", &[(0, "Miguel", "O lançamento é em março.")]),
            meeting(
                "m2",
                "Abril",
                &[(0, "Jorge", "Adiamos o lançamento para abril.")],
            ),
        ];
        let value = grounded(
            "O que foi dito sobre o lançamento?",
            &meetings,
            "llama",
            |prompt| {
                assert!(prompt.contains("Março"));
                assert!(prompt.contains("Abril"));
                Ok("Março e abril.".to_string())
            },
        );
        assert_eq!(value["by"], "local");
        assert_eq!(value["answer"], "Março e abril.");
        assert_eq!(value["citations"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_proposal_is_not_a_decision() {
        let meetings = vec![meeting(
            "m1",
            "Design",
            &[(0, "Miguel", "Talvez fosse melhor outra cor.")],
        )];
        let answer = ask("O que ficou decidido?", &meetings);
        assert!(!answer.found);
        assert!(answer.citations.is_empty());
        assert_eq!(answer.answer, REFUSAL);
    }

    #[test]
    fn a_question_without_evidence_is_refused() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(0, "Miguel", "Vamos rever o ecrã inicial.")],
        )];
        let answer = ask("Quem falou do orçamento?", &meetings);
        assert!(!answer.found);
        assert_eq!(answer.answer, REFUSAL);
    }

    #[test]
    fn two_meetings_are_both_cited() {
        let meetings = vec![
            meeting("m1", "Março", &[(0, "Miguel", "O lançamento é em março.")]),
            meeting(
                "m2",
                "Abril",
                &[(0, "Jorge", "Adiamos o lançamento para abril.")],
            ),
        ];
        let answer = ask("O que foi dito sobre o lançamento?", &meetings);
        assert!(answer.found);
        assert_eq!(answer.citations.len(), 2);
        assert_eq!(answer.citations[0].title, "Março");
        assert_eq!(answer.citations[1].title, "Abril");
    }

    #[test]
    fn accents_in_the_question_match_plain_text() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(3_000, "Miguel", "Eu trato do relatório amanhã.")],
        )];
        let answer = ask("Quem ficou responsável pelo relatório?", &meetings);
        assert!(answer.found);
        assert_eq!(answer.citations[0].speaker, "Miguel");
        assert_eq!(answer.citations[0].at_ms, 3_000);
        assert!(answer.answer.contains("0:03"));
    }

    #[test]
    fn a_word_that_only_contains_a_name_is_not_the_name() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(0, "Ana", "O prazo é sexta.")],
        )];
        let answer = ask("quantum banana zebra", &meetings);
        assert!(!answer.found);
        assert!(answer.citations.is_empty());
    }

    #[test]
    fn a_named_speaker_filters_the_lines() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[
                (0, "Miguel", "O prazo é sexta."),
                (2_000, "Jorge", "O prazo é segunda."),
            ],
        )];
        let answer = ask("O que disse o Miguel sobre o prazo?", &meetings);
        assert!(answer.found);
        assert!(answer
            .citations
            .iter()
            .all(|citation| citation.speaker == "Miguel"));
    }

    #[test]
    fn the_model_answer_wins_and_keeps_the_lines() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(5_000, "Jorge", "Então fica combinado: sexta-feira.")],
        )];
        let value = grounded("O que ficou decidido?", &meetings, "llama", |prompt| {
            assert!(prompt.contains("Jorge"));
            Ok("Jorge said Friday.".to_string())
        });
        assert_eq!(value["by"], "local");
        assert_eq!(value["model"], "llama");
        assert_eq!(value["answer"], "Jorge said Friday.");
        assert_eq!(value["citations"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_silent_model_leaves_the_rules_in_place() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(5_000, "Jorge", "Então fica combinado: sexta-feira.")],
        )];
        let value = grounded("O que ficou decidido?", &meetings, "llama", |_| {
            Ok(String::new())
        });
        assert_eq!(value["by"], "transcript");
        assert_eq!(value["found"], true);
        assert!(value["note"].as_str().unwrap().contains("transcript"));
    }

    #[test]
    fn a_broken_model_says_why_and_still_answers() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(5_000, "Jorge", "Então fica combinado: sexta-feira.")],
        )];
        let value = grounded("What did we settle?", &meetings, "llama", |_| {
            Err("cannot reach the local model".to_string())
        });
        assert_eq!(value["by"], "transcript");
        assert_eq!(value["note"], "cannot reach the local model");
    }

    #[test]
    fn a_model_refusal_falls_back_to_the_line_in_the_transcript() {
        let meetings = vec![meeting(
            "m1",
            "Product Sync",
            &[(5_000, "Jorge", "Então fica combinado: sexta-feira.")],
        )];
        let value = grounded("O que ficou decidido?", &meetings, "llama", |_| {
            Ok("I cannot find that in the transcript.".to_string())
        });
        assert_eq!(value["by"], "transcript");
        assert_eq!(value["found"], true);
        assert!(value["answer"].as_str().unwrap().contains("combinado"));
        assert!(value["note"].as_str().unwrap().contains("transcript"));
    }
}
