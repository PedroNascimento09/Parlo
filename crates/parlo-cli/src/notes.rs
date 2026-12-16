// SPDX-License-Identifier: AGPL-3.0-only
use crate::meeting::Meeting;

pub fn markdown(meeting: &Meeting) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", meeting.title.trim()));
    let decisions = crate::decisions::for_meeting(meeting);
    if !decisions.is_empty() {
        out.push_str("## Decisions\n\n");
        for decision in &decisions {
            if decision.manual.is_some() {
                out.push_str(&format!(
                    "- {} · {}\n",
                    decision.speaker,
                    decision.text.trim()
                ));
                continue;
            }
            out.push_str(&format!(
                "- {} · {} · {}{}\n",
                stamp(decision.at_ms),
                decision.speaker,
                decision.text.trim(),
                match decision.supersedes {
                    Some(replaced) => format!(" (replaces the one at {})", stamp(replaced)),
                    None => String::new(),
                }
            ));
        }
        out.push('\n');
    }
    let actions = crate::actions::for_meeting(meeting);
    if !actions.is_empty() {
        out.push_str("## Action items\n\n");
        for action in &actions {
            let due = match (action.manual.is_some(), action.due.as_deref()) {
                (true, _) => String::new(),
                (false, Some(due)) => format!(" · {due}"),
                (false, None) => " · no date".to_string(),
            };
            out.push_str(&format!(
                "- {}{}{due} · {}\n",
                if action.done { "[done] " } else { "" },
                action.owner,
                action.text.trim()
            ));
        }
        out.push('\n');
    }
    let questions = crate::questions::for_meeting(meeting);
    if !questions.is_empty() {
        out.push_str("## Questions\n\n");
        for question in &questions {
            if question.manual.is_some() {
                out.push_str(&format!(
                    "- {} · {}\n",
                    question.speaker,
                    question.text.trim()
                ));
                continue;
            }
            out.push_str(&format!(
                "- {} · {} · {}\n",
                stamp(question.at_ms),
                question.speaker,
                question.text.trim()
            ));
        }
        out.push('\n');
    }
    let notes: Vec<_> = meeting
        .segments
        .iter()
        .filter(|segment| segment.speaker == "Note")
        .collect();
    if !notes.is_empty() {
        out.push_str("## Notes\n\n");
        for note in notes {
            out.push_str(&format!("- {} · {}\n", stamp(note.at_ms), note.text.trim()));
        }
        out.push('\n');
    }
    if meeting
        .segments
        .iter()
        .any(|segment| segment.speaker != "Note")
    {
        out.push_str("## Transcript\n\n");
        for segment in meeting
            .segments
            .iter()
            .filter(|segment| segment.speaker != "Note")
        {
            out.push_str(&format!(
                "- [{}] {}: {}\n",
                stamp(segment.at_ms),
                segment.spoken_by(),
                segment.text.trim()
            ));
        }
    }
    out
}

pub fn followup(meeting: &Meeting) -> (String, String) {
    let title = meeting.title.trim();
    let subject = if title.is_empty() {
        "Follow-up".to_string()
    } else {
        format!("Follow-up: {title}")
    };
    let mut sections = String::new();
    let decisions = crate::decisions::for_meeting(meeting);
    if !decisions.is_empty() {
        sections.push_str("Decisions\n");
        for decision in &decisions {
            sections.push_str(&format!("- {}\n", decision.text.trim()));
        }
        sections.push('\n');
    }
    let actions = crate::actions::for_meeting(meeting);
    if !actions.is_empty() {
        sections.push_str("Next steps\n");
        for action in &actions {
            let due = action
                .due
                .as_deref()
                .map(|due| format!(" ({due})"))
                .unwrap_or_default();
            sections.push_str(&format!(
                "- {}{due}: {}\n",
                action.owner,
                action.text.trim()
            ));
        }
        sections.push('\n');
    }
    let questions = crate::questions::for_meeting(meeting);
    if !questions.is_empty() {
        sections.push_str("Questions\n");
        for question in &questions {
            sections.push_str(&format!(
                "- {}: {}\n",
                question.speaker,
                question.text.trim()
            ));
        }
        sections.push('\n');
    }
    let mut body = String::from("Hi,\n\nThanks for the time today. ");
    if sections.is_empty() {
        body.push_str("I did not mark a decision or a next step in this meeting yet.\n\nBest,\n");
        return (subject, body);
    }
    body.push_str("What I wrote down:\n\n");
    body.push_str(&sections);
    body.push_str("Best,\n");
    (subject, body)
}

pub fn file_name(meeting: &Meeting) -> String {
    format!("{}.md", file_stem(meeting))
}

pub fn export_name(meeting: &Meeting, extension: &str) -> String {
    format!("{}.{extension}", file_stem(meeting))
}

pub fn file_stem(meeting: &Meeting) -> String {
    let mut name: String = meeting
        .title
        .trim()
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect();
    while name.contains("--") {
        name = name.replace("--", "-");
    }
    let name = name.trim_matches('-');
    if name.is_empty() {
        "meeting".to_string()
    } else {
        name.to_string()
    }
}

fn subtitle_stamp(ms: u64, comma: bool) -> String {
    let hours = ms / 3_600_000;
    let minutes = (ms / 60_000) % 60;
    let seconds = (ms / 1_000) % 60;
    let millis = ms % 1_000;
    let separator = if comma { ',' } else { '.' };
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{millis:03}")
}

fn spoken(meeting: &Meeting) -> Vec<&crate::meeting::Segment> {
    meeting
        .segments
        .iter()
        .filter(|segment| segment.speaker != "Note")
        .collect()
}

fn cue_end(lines: &[&crate::meeting::Segment], index: usize) -> u64 {
    let start = lines[index].at_ms;
    lines
        .get(index + 1)
        .map(|segment| segment.at_ms.max(start + 1_000))
        .unwrap_or(start + 4_000)
}

pub fn srt(meeting: &Meeting) -> String {
    let lines = spoken(meeting);
    let mut out = String::new();
    for (index, segment) in lines.iter().enumerate() {
        let start = segment.at_ms;
        let end = cue_end(&lines, index);
        out.push_str(&format!(
            "{}\n{} --> {}\n{}: {}\n\n",
            index + 1,
            subtitle_stamp(start, true),
            subtitle_stamp(end, true),
            segment.spoken_by(),
            segment.text.trim()
        ));
    }
    out
}

pub fn vtt(meeting: &Meeting) -> String {
    let lines = spoken(meeting);
    let mut out = String::from("WEBVTT\n\n");
    for (index, segment) in lines.iter().enumerate() {
        let start = segment.at_ms;
        let end = cue_end(&lines, index);
        out.push_str(&format!(
            "{} --> {}\n{}: {}\n\n",
            subtitle_stamp(start, false),
            subtitle_stamp(end, false),
            segment.spoken_by(),
            segment.text.trim()
        ));
    }
    out
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn html(meeting: &Meeting) -> String {
    let title = html_escape(meeting.title.trim());
    let decisions = crate::decisions::for_meeting(meeting);
    let actions = crate::actions::for_meeting(meeting);
    let mut body = String::new();
    body.push_str("<h2>Decisions</h2>");
    if decisions.is_empty() {
        body.push_str("<p class=\"none\">No decision was marked.</p>");
    } else {
        body.push_str("<ul>");
        for decision in &decisions {
            if decision.manual.is_some() {
                body.push_str(&format!(
                    "<li><strong>{}</strong> · {}</li>",
                    html_escape(&decision.speaker),
                    html_escape(decision.text.trim())
                ));
                continue;
            }
            body.push_str(&format!(
                "<li><strong>{}</strong> <span class=\"at\">{}</span> · {}</li>",
                html_escape(&decision.speaker),
                stamp(decision.at_ms),
                html_escape(decision.text.trim())
            ));
        }
        body.push_str("</ul>");
    }
    body.push_str("<h2>Actions</h2>");
    if actions.is_empty() {
        body.push_str("<p class=\"none\">No task was picked up.</p>");
    } else {
        body.push_str("<ul>");
        for action in &actions {
            let closed = action.done;
            let due = action
                .due
                .as_deref()
                .map(|due| format!(" · {}", html_escape(due)))
                .unwrap_or_default();
            body.push_str(&format!(
                "<li>{}<strong>{}</strong>{due}: {}</li>",
                if closed { "[done] " } else { "" },
                html_escape(&action.owner),
                html_escape(action.text.trim())
            ));
        }
        body.push_str("</ul>");
    }
    let questions = crate::questions::for_meeting(meeting);
    body.push_str("<h2>Questions</h2>");
    if questions.is_empty() {
        body.push_str("<p class=\"none\">No question was picked up.</p>");
    } else {
        body.push_str("<ul>");
        for question in &questions {
            if question.manual.is_some() {
                body.push_str(&format!(
                    "<li><strong>{}</strong> · {}</li>",
                    html_escape(&question.speaker),
                    html_escape(question.text.trim())
                ));
                continue;
            }
            body.push_str(&format!(
                "<li><strong>{}</strong> <span class=\"at\">{}</span> · {}</li>",
                html_escape(&question.speaker),
                stamp(question.at_ms),
                html_escape(question.text.trim())
            ));
        }
        body.push_str("</ul>");
    }
    body.push_str("<h2>Transcript</h2>");
    let lines = spoken(meeting);
    if lines.is_empty() {
        body.push_str("<p class=\"none\">Nothing was said.</p>");
    } else {
        for segment in &lines {
            body.push_str(&format!(
                "<p class=\"line\"><strong>{}</strong> <span class=\"at\">{}</span><br>{}</p>",
                html_escape(segment.spoken_by()),
                stamp(segment.at_ms),
                html_escape(segment.text.trim())
            ));
        }
    }
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title><style>body{{margin:0;background:#f6f5f2;color:#1d1d1b;font:16px/1.55 -apple-system,Segoe UI,Roboto,sans-serif}}main{{max-width:720px;margin:0 auto;padding:40px 20px 64px}}h1{{font-size:30px;line-height:1.2;margin:0 0 6px}}h2{{font-size:14px;letter-spacing:.06em;text-transform:uppercase;color:#6b6b66;margin:34px 0 10px}}p{{margin:0 0 10px}}ul{{margin:0;padding-left:20px}}li{{margin-bottom:6px}}.at{{color:#8a8a84;font-size:12px;font-variant-numeric:tabular-nums}}.line{{margin:0 0 12px}}.none{{color:#8a8a84}}.foot{{margin-top:34px;color:#8a8a84;font-size:12px}}</style></head><body><main><h1>{title}</h1><p class=\"foot\">{}</p>{body}<p class=\"foot\">Written by Parlo on the computer that held the call. Your own notes stay out of this page.</p></main></body></html>",
        html_escape(meeting.title.trim())
    )
}

fn stamp(ms: u64) -> String {
    let hours = ms / 3_600_000;
    let minutes = (ms / 60_000) % 60;
    let seconds = (ms / 1_000) % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::Segment;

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
    fn the_title_opens_the_file() {
        let text = markdown(&meeting(&[]));
        assert_eq!(text, "# Product Sync\n\n");
    }

    #[test]
    fn decisions_come_before_the_transcript() {
        let text = markdown(&meeting(&[
            (0, "Miguel", "Bom dia a todos."),
            (5_000, "Miguel", "Decidimos aprovar o orçamento."),
        ]));
        let decisions = text.find("## Decisions").expect("decisions");
        let transcript = text.find("## Transcript").expect("transcript");
        assert!(decisions < transcript);
        assert!(text.contains("- 00:05 · Miguel · Decidimos aprovar o orçamento.\n"));
    }

    #[test]
    fn a_replaced_decision_names_the_one_it_replaced() {
        let text = markdown(&meeting(&[
            (0, "Miguel", "Decidimos que o lançamento é em março."),
            (
                61_000,
                "Jorge",
                "Afinal decidimos adiar o lançamento para abril.",
            ),
        ]));
        let decisions = text.split("## Transcript").next().unwrap_or(&text);
        assert!(decisions.contains("(replaces the one at 00:00)"), "{text}");
        assert!(!decisions.contains("em março"), "{text}");
    }

    #[test]
    fn an_action_carries_its_owner_and_its_due_phrase() {
        let text = markdown(&meeting(&[(
            3_000,
            "Miguel",
            "Eu envio o relatório amanhã.",
        )]));
        assert!(
            text.contains("## Action items\n\n- Miguel · amanhã · Eu envio o relatório amanhã.\n"),
            "{text}"
        );
    }

    #[test]
    fn a_note_is_kept_apart_from_the_transcript() {
        let text = markdown(&meeting(&[(0, "Note", "Perguntar o preço.")]));
        assert!(
            text.contains("## Notes\n\n- 00:00 · Perguntar o preço.\n"),
            "{text}"
        );
        assert!(!text.contains("## Transcript"), "{text}");
        assert!(!text.contains("[00:00] Note:"), "{text}");
    }

    #[test]
    fn every_line_of_the_transcript_names_who_spoke() {
        let text = markdown(&meeting(&[
            (0, "Speaker 1", "Bom dia."),
            (3_000, "Speaker 2", "Boa tarde."),
        ]));
        assert!(text.contains("- [00:00] Speaker 1: Bom dia.\n"));
        assert!(text.contains("- [00:03] Speaker 2: Boa tarde.\n"));
    }

    #[test]
    fn a_follow_up_names_the_decisions_and_the_owners() {
        let (subject, body) = followup(&meeting(&[
            (0, "Miguel", "Decidimos aprovar o orçamento."),
            (4_000, "Ana", "Eu envio os bilhetes até dia 10."),
        ]));
        assert_eq!(subject, "Follow-up: Product Sync");
        assert!(
            body.contains("Decisions\n- Decidimos aprovar o orçamento."),
            "{body}"
        );
        assert!(
            body.contains("Ana") && body.contains("até dia 10"),
            "{body}"
        );
    }

    #[test]
    fn questions_are_listed_and_short_subtitle_cues_last_a_second() {
        let sample = meeting(&[
            (0, "Ana", "The launch moves to Thursday."),
            (200, "Rui", "Who owns the pricing page?"),
            (1_500, "Ana", "I will send the deck on Friday."),
        ]);
        let subtitles = srt(&sample);
        assert!(
            subtitles.contains("00:00:00,000 --> 00:00:01,000\nAna: The launch moves to Thursday."),
            "{subtitles}"
        );
        assert!(
            subtitles.contains("00:00:00,200 --> 00:00:01,500\nRui: Who owns the pricing page?"),
            "{subtitles}"
        );
        let captions = vtt(&sample);
        assert!(
            captions.contains("00:00:00.000 --> 00:00:01.000\nAna: The launch moves to Thursday."),
            "{captions}"
        );
        let text = markdown(&sample);
        assert!(
            text.contains("## Questions\n\n- 00:00 · Rui · Who owns the pricing page?\n"),
            "{text}"
        );
        let page = html(&sample);
        assert!(page.contains("<h2>Questions</h2>"), "{page}");
        assert!(page.contains("Who owns the pricing page?"), "{page}");
    }

    #[test]
    fn added_items_appear_without_a_time_in_the_exports() {
        let mut item = meeting(&[(0, "Miguel", "Eu envio o relatório amanhã.")]);
        item.add_manual(crate::meeting::ManualKind::Task, "Book the room")
            .unwrap();
        item.add_manual(crate::meeting::ManualKind::Decision, "Launch on Thursday")
            .unwrap();
        item.add_manual(crate::meeting::ManualKind::Question, "Who signs off?")
            .unwrap();
        item.set_manual_done(crate::meeting::ManualKind::Task, 0, true)
            .unwrap();
        let text = markdown(&item);
        assert!(text.contains("- [done] You · Book the room"), "{text}");
        assert!(text.contains("- You · Launch on Thursday"), "{text}");
        assert!(text.contains("- You · Who signs off?"), "{text}");
        let page = html(&item);
        assert!(
            page.contains("[done] <strong>You</strong>: Book the room"),
            "{page}"
        );
        assert!(
            page.contains("<li><strong>You</strong> · Launch on Thursday</li>"),
            "{page}"
        );
    }

    #[test]
    fn the_file_name_follows_the_title() {
        assert_eq!(file_name(&meeting(&[])), "product-sync.md");
        let mut untitled = meeting(&[]);
        untitled.title = "  ".to_string();
        assert_eq!(file_name(&untitled), "meeting.md");
    }
}
