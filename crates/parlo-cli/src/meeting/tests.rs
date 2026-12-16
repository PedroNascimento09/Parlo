use super::*;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("parlo-meeting-{name}-{}", new_id()));
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn sample() -> Meeting {
    import(
        "Product Sync",
        "Jorge: Olá, tudo bem, Miguel?\n\
         Miguel: Sim, tudo bem.\n\
         Miguel: [00:12] Posso tratar disso amanhã.\n\
         sem marcador nenhum",
    )
    .unwrap()
}

#[test]
fn two_imports_never_share_an_id() {
    let first = sample();
    let second = sample();
    assert_ne!(first.id, second.id);
}

#[test]
fn the_parser_keeps_the_markers_and_the_timestamp() {
    let meeting = sample();
    assert_eq!(meeting.segments.len(), 4);
    assert_eq!(meeting.segments[0].speaker, "Jorge");
    assert_eq!(meeting.segments[2].at_ms, 12_000);
    assert_eq!(meeting.segments[3].speaker, "Miguel");
}

#[test]
fn a_name_applies_to_every_earlier_segment() {
    let mut meeting = sample();
    let touched = name_speaker(&mut meeting, "Miguel", Some("Miguel"), "Sim, tudo bem.").unwrap();
    assert_eq!(touched, 3);
    assert_eq!(meeting.speakers(), vec!["Jorge", "Miguel"]);
    assert_eq!(meeting.segments[1].spoken_by(), "Miguel");
    assert_eq!(meeting.segments[1].speaker, "Miguel");
    assert_eq!(
        meeting.segments[1].name.as_ref().unwrap().evidence,
        "Sim, tudo bem."
    );
}

#[test]
fn a_name_without_evidence_is_refused() {
    let mut meeting = sample();
    assert!(name_speaker(&mut meeting, "Miguel", Some("Miguel"), "  ").is_err());
    assert!(meeting.segments[1].name.is_none());
}

#[test]
fn clearing_a_name_goes_back_to_the_marker() {
    let mut meeting = sample();
    name_speaker(&mut meeting, "Jorge", Some("Jorge Silva"), "Olá").unwrap();
    name_speaker(&mut meeting, "Jorge", None, "").unwrap();
    assert_eq!(meeting.segments[0].spoken_by(), "Jorge");
    assert!(meeting.segments[0].name.is_none());
}

#[test]
fn naming_a_speaker_that_never_spoke_is_an_error() {
    let mut meeting = sample();
    assert!(name_speaker(&mut meeting, "Speaker 9", Some("Ana"), "olá").is_err());
}

#[test]
fn a_meeting_round_trips_through_the_folder() {
    let folder = scratch("roundtrip");
    let meeting = sample();
    save_in(&folder, &meeting).unwrap();
    assert_eq!(load_in(&folder, &meeting.id).unwrap(), meeting);
    assert_eq!(list_in(&folder).len(), 1);
    assert_eq!(list_in(&folder)[0].title, "Product Sync");
    delete_in(&folder, &meeting.id).unwrap();
    assert!(list_in(&folder).is_empty());
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn clearing_removes_every_meeting() {
    let folder = scratch("clear");
    save_in(&folder, &sample()).unwrap();
    save_in(&folder, &sample()).unwrap();
    assert_eq!(list_in(&folder).len(), 2);
    clear_in(&folder).unwrap();
    assert!(list_in(&folder).is_empty());
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_live_meeting_starts_empty_and_named() {
    let meeting = start_with("  Design review  ", None).unwrap();
    assert_eq!(meeting.title, "Design review");
    assert!(meeting.segments.is_empty());
    assert_eq!(start_with("   ", None).unwrap().title, "Meeting");
}

#[test]
fn a_meeting_records_the_speaker_count_it_was_given() {
    assert_eq!(start_with("Retro", Some(3)).unwrap().speaker_hint, Some(3));
    assert_eq!(start_with("Retro", None).unwrap().speaker_hint, None);
    assert!(start_with("Retro", Some(0)).is_err());
    assert!(start_with("Retro", Some(21)).is_err());
}

#[test]
fn the_speaker_count_survives_a_restart() {
    let folder = scratch("hint");
    let meeting = start_with("Planning", Some(4)).unwrap();
    save_in(&folder, &meeting).unwrap();
    assert_eq!(load_in(&folder, &meeting.id).unwrap().speaker_hint, Some(4));
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_segment_is_appended_with_the_speaker_and_the_moment() {
    let mut meeting = start_with("Retro", None).unwrap();
    assert_eq!(
        append(&mut meeting, "", "Primeira frase.", 1500).unwrap(),
        1
    );
    append(&mut meeting, "Ana", "Segunda frase.", 4200).unwrap();
    assert_eq!(meeting.segments[0].speaker, "Me");
    assert_eq!(meeting.segments[0].at_ms, 1500);
    assert_eq!(meeting.segments[1].speaker, "Ana");
    assert_eq!(meeting.speakers(), vec!["Me", "Ana"]);
}

#[test]
fn an_empty_segment_is_refused() {
    let mut meeting = start_with("Retro", None).unwrap();
    assert!(append(&mut meeting, "Me", "   ", 0).is_err());
    assert!(meeting.segments.is_empty());
}

#[test]
fn a_live_meeting_round_trips_through_the_folder() {
    let folder = scratch("live");
    let mut meeting = start_with("Planning", None).unwrap();
    append(&mut meeting, "Me", "Fica para sexta.", 2000).unwrap();
    save_in(&folder, &meeting).unwrap();
    let kept = load_in(&folder, &meeting.id).unwrap();
    assert_eq!(kept.segments.len(), 1);
    assert_eq!(kept.segments[0].text, "Fica para sexta.");
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_person_who_answers_by_name_takes_the_name() {
    let mut meeting = start_with("Call", None).unwrap();
    append(&mut meeting, "Me", "Bruno, vens amanhã?", 1000).unwrap();
    append(&mut meeting, "Speaker 2", "Venho.", 2500).unwrap();
    append(&mut meeting, "Speaker 2", "Até amanhã.", 4000).unwrap();
    assert_eq!(infer_names(&mut meeting), 2);
    assert_eq!(meeting.speakers(), vec!["Me", "Bruno"]);
    assert_eq!(
        meeting.segments[1].name.as_ref().unwrap().evidence,
        "Bruno, vens amanhã?"
    );
}

#[test]
fn a_self_introduction_names_the_speaker() {
    let mut meeting = start_with("Call", None).unwrap();
    append(&mut meeting, "Me", "Hi, I'm Ana, from support.", 1000).unwrap();
    append(&mut meeting, "Me", "The refund is approved.", 3000).unwrap();
    assert_eq!(infer_names(&mut meeting), 2);
    assert_eq!(meeting.speakers(), vec!["Ana"]);
}

#[test]
fn a_late_answer_does_not_take_the_name() {
    let mut meeting = start_with("Call", None).unwrap();
    append(&mut meeting, "Me", "Bruno, tudo bem?", 1000).unwrap();
    append(&mut meeting, "Speaker 2", "Tudo.", 30_000).unwrap();
    assert_eq!(infer_names(&mut meeting), 0);
    assert_eq!(meeting.speakers(), vec!["Me", "Speaker 2"]);
}

#[test]
fn one_name_belongs_to_one_speaker() {
    let mut meeting = start_with("Call", None).unwrap();
    append(&mut meeting, "Me", "I'm Ana.", 0).unwrap();
    append(&mut meeting, "Speaker 2", "Ana, e o relatório?", 0).unwrap();
    append(&mut meeting, "Speaker 3", "Já está feito.", 0).unwrap();
    infer_names(&mut meeting);
    assert_eq!(meeting.speakers(), vec!["Ana", "Speaker 2", "Speaker 3"]);
}

#[test]
fn a_new_line_keeps_the_name_of_its_speaker() {
    let mut meeting = start_with("Call", None).unwrap();
    append(&mut meeting, "Me", "I'm Ana.", 0).unwrap();
    infer_names(&mut meeting);
    append(&mut meeting, "Me", "Second line.", 5000).unwrap();
    assert_eq!(meeting.segments[1].spoken_by(), "Ana");
    assert_eq!(meeting.speakers(), vec!["Ana"]);
}

#[test]
fn an_article_after_the_introduction_is_skipped() {
    let mut meeting = start_with("Call", None).unwrap();
    append(
        &mut meeting,
        "Speaker 1",
        "Eu trato da fatura, sou o Bruno aliás.",
        0,
    )
    .unwrap();
    infer_names(&mut meeting);
    assert_eq!(meeting.speakers(), vec!["Bruno"]);
}

#[test]
fn a_phrase_with_a_comma_is_not_a_name() {
    let mut meeting = start_with("Call", None).unwrap();
    append(
        &mut meeting,
        "Speaker 1",
        "Bom dia a todos, vamos começar.",
        0,
    )
    .unwrap();
    append(
        &mut meeting,
        "Speaker 2",
        "Ótimo, e a fatura, quem trata?",
        0,
    )
    .unwrap();
    append(&mut meeting, "Speaker 3", "Eu trato.", 0).unwrap();
    append(
        &mut meeting,
        "Speaker 4",
        "Agreed, we ship on Monday morning.",
        0,
    )
    .unwrap();
    append(&mut meeting, "Speaker 5", "Yes, I will review it.", 0).unwrap();
    assert_eq!(infer_names(&mut meeting), 0);
    assert_eq!(
        meeting.speakers(),
        vec![
            "Speaker 1",
            "Speaker 2",
            "Speaker 3",
            "Speaker 4",
            "Speaker 5"
        ]
    );
}

#[test]
fn a_leading_timestamp_keeps_the_speaker_and_the_name() {
    let mut meeting = import(
        "Sync",
        "[00:09] Ana: Bruno, consegues fechar isto?\n[00:14] Speaker 2: Consigo.",
    )
    .unwrap();
    assert_eq!(meeting.segments[0].speaker, "Ana");
    assert_eq!(meeting.segments[0].at_ms, 9_000);
    assert_eq!(meeting.segments[0].text, "Bruno, consegues fechar isto?");
    infer_names(&mut meeting);
    assert_eq!(meeting.segments[1].spoken_by(), "Bruno");
}

#[test]
fn a_segment_can_be_edited_and_read_again() {
    let mut meeting = sample();
    meeting.edit_segment(0, "Jorge", "Ola, tudo bem?").unwrap();
    assert_eq!(meeting.segments[0].text, "Ola, tudo bem?");
    assert!(meeting.edit_segment(0, "Nobody", "x").is_err());
    assert!(meeting.edit_segment(0, "Jorge", "  ").is_err());
}

#[test]
fn an_id_cannot_walk_out_of_the_folder() {
    let folder = scratch("id");
    assert!(path_for(&folder, "../escape").is_err());
    assert!(path_for(&folder, "a/b").is_err());
    assert!(path_for(&folder, "").is_err());
    assert!(path_for(&folder, "m123-abc").is_ok());
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn the_first_decision_names_the_meeting() {
    let meeting = import(
        "Meeting",
        "Ana: We agreed to launch on fourteen days.\nJoao: I will send the pricing numbers.",
    )
    .unwrap();
    assert_eq!(
        suggested_title(&meeting).as_deref(),
        Some("To launch on fourteen days.")
    );
}

#[test]
fn no_decision_means_no_suggested_title() {
    let meeting = import("Meeting", "Ana: Olá, tudo bem?").unwrap();
    assert_eq!(suggested_title(&meeting), None);
}

#[test]
fn a_long_decision_is_cut_to_a_title() {
    let meeting = import(
        "Meeting",
        "Ana: Decidimos aprovar o orçamento para o lançamento do produto na próxima sexta-feira.",
    )
    .unwrap();
    let title = suggested_title(&meeting).unwrap();
    assert!(title.chars().count() <= 61);
    assert!(title.ends_with('…'));
}

fn wav_bytes() -> Vec<u8> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&100u32.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&[0u8; 32]);
    wav
}

#[test]
fn a_clip_round_trips_and_leaves_with_its_meeting() {
    let folder = scratch("clip");
    let meeting = sample();
    save_in(&folder, &meeting).unwrap();
    let wav = wav_bytes();
    save_clip_in(&folder, &meeting.id, 12_000, &wav).unwrap();
    assert_eq!(clips_in(&folder, &meeting.id), vec![12_000]);
    assert_eq!(clip_in(&folder, &meeting.id, 12_000).unwrap(), wav);
    delete_in(&folder, &meeting.id).unwrap();
    assert!(clips_in(&folder, &meeting.id).is_empty());
}

#[test]
fn a_clip_must_be_a_wav_file() {
    let folder = scratch("clip-bad");
    let meeting = sample();
    save_in(&folder, &meeting).unwrap();
    assert!(save_clip_in(&folder, &meeting.id, 1_000, b"not a wav").is_err());
}

#[test]
fn a_clip_for_an_unknown_meeting_is_refused() {
    let folder = scratch("clip-absent");
    assert!(save_clip_in(&folder, "m404", 1_000, &wav_bytes()).is_err());
}

#[test]
fn an_srt_file_is_read_with_its_cues() {
    let meeting = import(
        "Call",
        "1\n00:00:05,000 --> 00:00:08,500\nAna: Hello there.\n\n2\n00:00:09,000 --> 00:00:12,000\nRui: We ship on Friday.",
    )
    .unwrap();
    assert_eq!(meeting.segments.len(), 2);
    assert_eq!(meeting.segments[0].at_ms, 5_000);
    assert_eq!(meeting.segments[0].speaker, "Ana");
    assert_eq!(meeting.segments[0].text, "Hello there.");
    assert_eq!(meeting.segments[1].at_ms, 9_000);
    assert_eq!(meeting.segments[1].speaker, "Rui");
}

#[test]
fn a_vtt_file_is_read_without_its_header() {
    let meeting = import(
        "Call",
        "WEBVTT\n\n00:00:02.000 --> 00:00:04.000\nAna: First line.\n\n00:00:04.500 --> 00:00:06.000\nAna: Second line.",
    )
    .unwrap();
    assert_eq!(meeting.segments.len(), 2);
    assert_eq!(meeting.segments[0].at_ms, 2_000);
    assert_eq!(meeting.segments[1].at_ms, 4_500);
    assert!(meeting
        .segments
        .iter()
        .all(|segment| segment.speaker == "Ana"));
}

#[test]
fn a_speaker_with_a_time_in_parentheses_is_read() {
    let meeting = import("Call", "Ana (00:12): The launch is ready.").unwrap();
    assert_eq!(meeting.segments[0].speaker, "Ana");
    assert_eq!(meeting.segments[0].at_ms, 12_000);
    assert_eq!(meeting.segments[0].text, "The launch is ready.");
}

#[test]
fn added_items_are_checked_and_removed_by_kind() {
    let mut meeting = sample();
    meeting
        .add_manual(ManualKind::Task, " Book the room ")
        .unwrap();
    meeting
        .add_manual(ManualKind::Decision, "Launch on Thursday")
        .unwrap();
    assert_eq!(meeting.manual[0].text, "Book the room");
    assert!(meeting.add_manual(ManualKind::Task, "  ").is_err());
    assert!(meeting
        .add_manual(ManualKind::Task, &"x".repeat(401))
        .is_err());
    assert!(meeting
        .set_manual_done(ManualKind::Decision, 1, true)
        .is_err());
    assert!(meeting.set_manual_done(ManualKind::Task, 1, true).is_err());
    meeting.set_manual_done(ManualKind::Task, 0, true).unwrap();
    assert!(meeting.manual[0].done);
    assert!(meeting.remove_manual(ManualKind::Task, 1).is_err());
    meeting.remove_manual(ManualKind::Decision, 1).unwrap();
    assert_eq!(meeting.manual.len(), 1);
}

#[test]
fn added_items_survive_the_folder() {
    let folder = scratch("manual");
    let mut meeting = sample();
    meeting
        .add_manual(ManualKind::Task, "Book the room")
        .unwrap();
    meeting.set_manual_done(ManualKind::Task, 0, true).unwrap();
    save_in(&folder, &meeting).unwrap();
    assert_eq!(load_in(&folder, &meeting.id).unwrap(), meeting);
    fs::remove_dir_all(&folder).unwrap();
}
