#[derive(Clone)]
pub struct Segment {
    pub text: String,
    pub speed: Option<f32>,
    pub emotion: Option<f32>,
    pub volume_db: Option<f32>,
    pub brightness: Option<f32>,
    pub pause_ms: u32,
    pub sound: Option<&'static str>,
    /// The emotion a tag names, in the spelling the emotion engine reads.
    pub tone: Option<&'static str>,
}

const KNOWN: &[&str] = &[
    "a poc a poc",
    "acelerando",
    "brilhante",
    "brincalhona",
    "cansada",
    "calorosa",
    "confiante",
    "dramática",
    "long pause",
    "muito devagar",
    "pausa curta",
    "pausa longa",
    "playful",
    "serious",
    "short pause",
    "surpreendida",
    "surprised",
    "séria",
    "tender",
    "tired",
    "very slow",
    "warm",
    "bright",
    "confident",
    "dramatic",
    "friendly",
    "meiga",
    "amigável",
    "alegre",
    "alegria",
    "angry",
    "animada",
    "animado",
    "arg",
    "arrabbiato",
    "aufgeregt",
    "bağırarak",
    "begejstret",
    "boos",
    "calm",
    "calma",
    "calme",
    "calmo",
    "chuchotant",
    "colere",
    "criant",
    "cridant",
    "de pressa",
    "depressa",
    "devagar",
    "dühösen",
    "en colere",
    "enfadat",
    "excite",
    "excited",
    "fast",
    "felice",
    "fericit",
    "fluesternd",
    "fluisterend",
    "froh",
    "furios",
    "furioso",
    "fısıltıyla",
    "glad",
    "grinende",
    "gritando",
    "grito",
    "gyorsan",
    "gülerek",
    "happy",
    "heyecanla",
    "hitaasti",
    "hitaen",
    "huokaus",
    "hurtigt",
    "hviskende",
    "hızlıca",
    "iloisesti",
    "irritado",
    "iç çekiş",
    "joyeux",
    "ked af det",
    "kiabálva",
    "klidně",
    "krzycząc",
    "křičíc",
    "lachend",
    "langsam",
    "langsamt",
    "langsomt",
    "langzaam",
    "lassan",
    "laugh",
    "laughing",
    "ledsen",
    "lenta",
    "lentamente",
    "lentement",
    "lento",
    "louder",
    "lugn",
    "mais alto",
    "mais baixo",
    "melancholic",
    "melancolico",
    "melancólico",
    "nadšeně",
    "nauraen",
    "naurahd",
    "naštvaně",
    "neutral",
    "nevetve",
    "neşeyle",
    "nopeasti",
    "normal",
    "nyugodtan",
    "opgewonden",
    "pausa",
    "pause",
    "podekscytowany",
    "pomalu",
    "quieter",
    "radostně",
    "ralentando",
    "rapida",
    "rapido",
    "rauhasti",
    "repede",
    "riant",
    "rient",
    "rindo",
    "risata",
    "riso",
    "rolig",
    "ruhig",
    "rychle",
    "rápido",
    "râzând",
    "sad",
    "sakin sakin",
    "schnell",
    "schreeuwend",
    "schreiend",
    "sepotem",
    "seufzer",
    "shout",
    "shouting",
    "sigh",
    "skrattande",
    "skrigende",
    "skrikande",
    "slow",
    "smiejac sie",
    "smutny",
    "smutně",
    "smějíc se",
    "snabbt",
    "soupir",
    "spokojnie",
    "suck",
    "sukk",
    "surullisesti",
    "suspin",
    "suspir",
    "suspiro",
    "sussurrando",
    "sussurro",
    "susurrando",
    "suttogva",
    "szeptem",
    "szomorúan",
    "szybko",
    "sóhaj",
    "tranquilo",
    "traurig",
    "trist",
    "triste",
    "tristeza",
    "upphetsad",
    "urla",
    "urlando",
    "velocemente",
    "verdrietig",
    "vidáman",
    "vihaisesti",
    "viskande",
    "vite",
    "vred",
    "vzdech",
    "wesolo",
    "westchnienie",
    "whisper",
    "whispering",
    "wolno",
    "wsciekly",
    "wutend",
    "xiuxiuejant",
    "yavaşça",
    "zangado",
    "zucht",
    "încet",
    "öfkeyle",
    "üzüntüyle",
    "şuurlu",
    "ήρεμος",
    "αναστεναγμός",
    "αργά",
    "γελώντας",
    "γρήγορα",
    "θυμωμένος",
    "λυπημένος",
    "φωνάζοντας",
    "χαρούμενος",
    "ψιθυριστά",
    "быстро",
    "вздох",
    "грустно",
    "зло",
    "зітхання",
    "крича",
    "медленно",
    "повільно",
    "пошепки",
    "радостно",
    "самотужньо",
    "сердито",
    "смеясь",
    "сміючись",
    "спокойно",
    "спокійно",
    "сумно",
    "швидко",
    "шёпотом",
];

/// The reaction tokens the OmniVoice tokenizer reads. The tag is the token,
/// because the model takes it verbatim and a name of our own would only blur it.
const REACTIONS: &[&str] = &[
    "confirmation-en",
    "dissatisfaction-hnn",
    "question-ah",
    "question-ei",
    "question-en",
    "question-oh",
    "question-yi",
    "surprise-ah",
    "surprise-oh",
    "surprise-wa",
    "surprise-yo",
];

/// Tags that open a scope and close it again: `[emphasis]` and `[spell]`.
const SCOPED: &[&str] = &["emphasis", "spell"];

fn is_known(raw: &str) -> bool {
    let tag = raw.trim().to_ascii_lowercase();
    KNOWN.contains(&tag.as_str())
        || REACTIONS.contains(&tag.as_str())
        || SCOPED.contains(&tag.as_str())
}

/// A word read letter by letter: `[spell]Parlo[/spell]` says P, a, r, l, o.
fn spelled(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars() {
        if character.is_whitespace() {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push(character);
    }
    out
}

/// The silence a pause tag asks for: `[pause 500ms]`, `[pause 1.5s]` or
/// `[pause 500]`, up to ten seconds. A bare `[pause]` is not this function.
fn pause_ms_of(raw: &str) -> Option<u32> {
    let lower = raw.trim().to_ascii_lowercase();
    let rest = lower
        .strip_prefix("pause")
        .or_else(|| lower.strip_prefix("pausa"))?
        .trim();
    let (number, seconds) = if let Some(number) = rest.strip_suffix("ms") {
        (number.trim(), false)
    } else if let Some(number) = rest.strip_suffix('s') {
        (number.trim(), true)
    } else {
        (rest, false)
    };
    let value: f32 = number.parse().ok()?;
    let millis = if seconds { value * 1000.0 } else { value };
    if !(0.0..=10_000.0).contains(&millis) {
        return None;
    }
    Some(millis.round() as u32)
}

/// The silence a blank line asks for, so a long read breathes at its paragraphs.
const PARAGRAPH_PAUSE_MS: u32 = 600;

fn pause_segment(pause_ms: u32) -> Segment {
    Segment {
        text: String::new(),
        speed: None,
        emotion: None,
        volume_db: None,
        brightness: None,
        pause_ms,
        sound: None,
        tone: None,
    }
}

/// The longest paragraph gap a request may ask for, in milliseconds.
pub const MAX_PARAGRAPH_GAP_MS: u32 = 5_000;

/// How a long read is laid out between its paragraphs, and whether the engine's
/// own silence at the head and the tail of the read is cut away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Narration {
    pub paragraph_gap_ms: u32,
    pub trim: bool,
}

impl Default for Narration {
    fn default() -> Self {
        Self {
            paragraph_gap_ms: PARAGRAPH_PAUSE_MS,
            trim: false,
        }
    }
}

/// A blank line starts a new paragraph: the words of one paragraph keep their
/// tags, and every paragraph opens neutral, so a mood never runs into the next
/// one by accident.
pub fn parse(text: &str, base_speed: Option<f32>, base_emotion: Option<f32>) -> Vec<Segment> {
    parse_with(text, base_speed, base_emotion, PARAGRAPH_PAUSE_MS)
}

pub fn parse_with(
    text: &str,
    base_speed: Option<f32>,
    base_emotion: Option<f32>,
    paragraph_gap_ms: u32,
) -> Vec<Segment> {
    let gap = paragraph_gap_ms.min(MAX_PARAGRAPH_GAP_MS);
    let normalised = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut segments: Vec<Segment> = Vec::new();
    for paragraph in normalised.split("\n\n") {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        if !segments.is_empty() && gap > 0 {
            segments.push(pause_segment(gap));
        }
        segments.extend(parse_paragraph(paragraph, base_speed, base_emotion));
    }
    segments
}

fn parse_paragraph(text: &str, base_speed: Option<f32>, base_emotion: Option<f32>) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    let mut words = String::new();
    let mut speed = base_speed.unwrap_or(1.0).clamp(0.5, 2.0);
    let mut emotion = base_emotion;
    let mut volume_db = 0.0f32;
    let mut brightness: Option<f32> = None;
    let mut sound: Option<&'static str> = None;
    let mut tone: Option<&'static str> = None;
    let mut spell = false;
    let mut scopes: Vec<(&'static str, f32)> = Vec::new();
    #[allow(clippy::too_many_arguments)]
    fn flush(
        words: &mut String,
        segments: &mut Vec<Segment>,
        base_speed: Option<f32>,
        speed: f32,
        emotion: Option<f32>,
        volume_db: f32,
        brightness: Option<f32>,
        sound: Option<&'static str>,
        tone: Option<&'static str>,
        spell: bool,
    ) {
        let text = words.trim().to_string();
        words.clear();
        if text.is_empty() {
            return;
        }
        let text = if spell { spelled(&text) } else { text };
        let pace = (base_speed.is_some() || (speed - 1.0).abs() > 0.01)
            .then_some((speed * 100.0).round() / 100.0)
            .filter(|pace| (0.5..=2.0).contains(pace));
        segments.push(Segment {
            text,
            speed: pace,
            emotion,
            volume_db: (volume_db.abs() > 0.01).then_some(volume_db),
            brightness,
            pause_ms: 0,
            sound,
            tone,
        });
    }
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'[' {
            if let Some(close) = text[index..].find(']') {
                let raw = &text[index + 1..index + close];
                if let Some(ms) = pause_ms_of(raw) {
                    flush(
                        &mut words,
                        &mut segments,
                        base_speed,
                        speed,
                        emotion,
                        volume_db,
                        brightness,
                        sound,
                        tone,
                        spell,
                    );
                    segments.push(Segment {
                        text: String::new(),
                        speed: None,
                        emotion: None,
                        volume_db: None,
                        brightness: None,
                        pause_ms: ms,
                        sound: None,
                        tone: None,
                    });
                    index += close + 1;
                    continue;
                }
                if let Some(name) = raw.trim().strip_prefix('/') {
                    let name = name.trim().to_ascii_lowercase();
                    if matches!(name.as_str(), "slow" | "fast" | "emphasis" | "spell") {
                        flush(
                            &mut words,
                            &mut segments,
                            base_speed,
                            speed,
                            emotion,
                            volume_db,
                            brightness,
                            sound,
                            tone,
                            spell,
                        );
                        sound = None;
                        tone = None;
                        if name == "spell" {
                            spell = false;
                        } else {
                            let open = match name.as_str() {
                                "slow" => "slow",
                                "fast" => "fast",
                                _ => "emphasis",
                            };
                            if let Some(position) = scopes.iter().rposition(|(tag, _)| *tag == open)
                            {
                                speed = scopes.remove(position).1;
                            }
                        }
                        index += close + 1;
                        continue;
                    }
                }
                if is_known(raw) {
                    let tag = raw.trim().to_ascii_lowercase();
                    flush(
                        &mut words,
                        &mut segments,
                        base_speed,
                        speed,
                        emotion,
                        volume_db,
                        brightness,
                        sound,
                        tone,
                        spell,
                    );
                    sound = None;
                    tone = None;
                    match tag.as_str() {
                        "whispering" | "whisper" | "sussurrando" | "sussurro" | "susurrando"
                        | "chuchotant" | "fluesternd" | "fluisterend" | "viskande"
                        | "hviskende" | "hitaen" | "szeptem" | "sepotem" | "fısıltıyla"
                        | "ψιθυριστά" | "шёпотом" | "пошепки" | "suttogva" | "xiuxiuejant" =>
                        {
                            speed = (speed * 0.8).clamp(0.5, 2.0);
                            emotion = Some(emotion.unwrap_or(0.5).min(0.5));
                            volume_db = -10.0;
                            brightness = Some(-0.3);
                            sound = Some("whisper");
                        }
                        "shouting"
                        | "shout"
                        | "gritando"
                        | "grito"
                        | "criant"
                        | "schreiend"
                        | "urlando"
                        | "schreeuwend"
                        | "skrikande"
                        | "skrigende"
                        | "naurahd"
                        | "krzycząc"
                        | "křičíc"
                        | "bağırarak"
                        | "φωνάζοντας"
                        | "крича"
                        | "kiabálva"
                        | "cridant"
                        | "urla" => {
                            speed = (speed * 1.15).clamp(0.5, 2.0);
                            emotion = Some(1.9);
                            volume_db = 5.0;
                        }
                        "excited"
                        | "animado"
                        | "animada"
                        | "alegre"
                        | "happy"
                        | "alegria"
                        | "excite"
                        | "joyeux"
                        | "aufgeregt"
                        | "froh"
                        | "felice"
                        | "opgewonden"
                        | "upphetsad"
                        | "glad"
                        | "begejstret"
                        | "iloisesti"
                        | "podekscytowany"
                        | "wesolo"
                        | "nadšeně"
                        | "radostně"
                        | "heyecanla"
                        | "neşeyle"
                        | "χαρούμενος"
                        | "радостно"
                        | "vidáman"
                        | "fericit" => {
                            speed = (speed * 1.1).clamp(0.5, 2.0);
                            emotion = Some(1.7);
                            volume_db = 2.0;
                            tone = Some("excited");
                        }
                        "sad" | "triste" | "tristeza" | "melancholic" | "melancolico"
                        | "melancólico" | "traurig" | "verdrietig" | "ledsen" | "ked af det"
                        | "surullisesti" | "smutny" | "smutně" | "üzüntüyle" | "λυπημένος"
                        | "грустно" | "сумно" | "szomorúan" | "trist" => {
                            speed = (speed * 0.9).clamp(0.5, 2.0);
                            emotion = Some(0.2);
                            tone = Some("sad");
                        }
                        "calm" | "calmo" | "calma" | "tranquilo" | "calme" | "ruhig" | "lugn"
                        | "rolig" | "rauhasti" | "spokojnie" | "klidně" | "sakin sakin"
                        | "ήρεμος" | "спокойно" | "спокійно" | "nyugodtan" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            emotion = Some(0.45);
                            tone = Some("calm");
                        }
                        "angry" | "zangado" | "irritado" | "furioso" | "colere" | "en colere"
                        | "wutend" | "arrabbiato" | "boos" | "arg" | "vred" | "vihaisesti"
                        | "wsciekly" | "naštvaně" | "öfkeyle" | "θυμωμένος" | "зло" | "сердито"
                        | "dühösen" | "furios" | "enfadat" => {
                            speed = (speed * 1.05).clamp(0.5, 2.0);
                            emotion = Some(1.8);
                            tone = Some("angry");
                        }
                        "laughing" | "laugh" | "riso" | "rindo" | "riant" | "lachend"
                        | "risata" | "skrattande" | "grinende" | "nauraen" | "smiejac sie"
                        | "smějíc se" | "gülerek" | "γελώντας" | "смеясь" | "сміючись"
                        | "nevetve" | "râzând" | "rient" => {
                            emotion = Some(1.6);
                            sound = Some("laughter");
                        }
                        "slow" | "devagar" | "lento" | "lenta" | "ralentando" | "lentement"
                        | "langsam" | "lentamente" | "langzaam" | "langsamt" | "langsomt"
                        | "hitaasti" | "wolno" | "pomalu" | "yavaşça" | "αργά" | "медленно"
                        | "повільно" | "lassan" | "încet" | "a poc a poc" => {
                            scopes.push(("slow", speed));
                            speed = (speed * 0.8).clamp(0.5, 2.0);
                        }
                        "fast" | "rapido" | "rápido" | "rapida" | "depressa" | "acelerando"
                        | "vite" | "schnell" | "velocemente" | "snel" | "snabbt" | "hurtigt"
                        | "nopeasti" | "szybko" | "rychle" | "hızlıca" | "γρήγορα" | "быстро"
                        | "швидко" | "gyorsan" | "repede" | "de pressa" => {
                            scopes.push(("fast", speed));
                            speed = (speed * 1.25).clamp(0.5, 2.0);
                        }
                        "emphasis" => {
                            scopes.push(("emphasis", speed));
                            speed = (speed * 0.92).clamp(0.5, 2.0);
                        }
                        "spell" => spell = true,
                        "louder" | "mais alto" => volume_db = 6.0,
                        "quieter" | "mais baixo" => volume_db = -6.0,
                        "normal" | "neutral" => volume_db = 0.0,
                        "pause" | "pausa" | "pauza" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 400,
                            sound: None,
                            tone: None,
                        }),
                        "long pause" | "pausa longa" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 900,
                            sound: None,
                            tone: None,
                        }),
                        "short pause" | "pausa curta" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 200,
                            sound: None,
                            tone: None,
                        }),
                        "sigh"
                        | "suspiro"
                        | "soupir"
                        | "seufzer"
                        | "zucht"
                        | "suck"
                        | "sukk"
                        | "huokaus"
                        | "westchnienie"
                        | "iç çekiş"
                        | "αναστεναγμός"
                        | "вздох"
                        | "зітхання"
                        | "sóhaj"
                        | "suspin"
                        | "suspir"
                        | "vzdech" => {
                            segments.push(Segment {
                                text: String::new(),
                                speed: None,
                                emotion: None,
                                volume_db: None,
                                brightness: None,
                                pause_ms: 300,
                                sound: None,
                                tone: None,
                            });
                            sound = Some("sigh");
                        }
                        "very slow" | "muito devagar" => {
                            speed = (speed * 0.7).clamp(0.5, 2.0);
                            brightness = Some(-0.1);
                        }
                        "warm" | "calorosa" => {
                            brightness = Some(-0.35);
                            emotion = Some(emotion.unwrap_or(0.9));
                            tone = Some("warm");
                        }
                        "bright" | "brilhante" => {
                            brightness = Some(0.35);
                            emotion = Some(emotion.unwrap_or(1.1));
                            tone = Some("bright");
                        }
                        "serious" | "séria" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            brightness = Some(-0.15);
                            emotion = Some(0.6);
                            tone = Some("serious");
                        }
                        "playful" | "brincalhona" => {
                            speed = (speed * 1.05).clamp(0.5, 2.0);
                            brightness = Some(0.2);
                            emotion = Some(1.4);
                            tone = Some("playful");
                        }
                        "surprised" | "surpreendida" => {
                            speed = (speed * 1.1).clamp(0.5, 2.0);
                            brightness = Some(0.15);
                            emotion = Some(1.5);
                            tone = Some("surprised");
                        }
                        "tender" | "meiga" => {
                            speed = (speed * 0.9).clamp(0.5, 2.0);
                            brightness = Some(-0.3);
                            emotion = Some(0.4);
                            volume_db = -3.0;
                            tone = Some("tender");
                        }
                        "confident" | "confiante" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            brightness = Some(0.1);
                            emotion = Some(1.1);
                            tone = Some("confident");
                        }
                        "dramatic" | "dramática" => {
                            speed = (speed * 0.85).clamp(0.5, 2.0);
                            brightness = Some(-0.1);
                            emotion = Some(1.4);
                            tone = Some("dramatic");
                        }
                        "tired" | "cansada" => {
                            speed = (speed * 0.85).clamp(0.5, 2.0);
                            brightness = Some(-0.2);
                            emotion = Some(0.2);
                            volume_db = -4.0;
                            tone = Some("tired");
                        }
                        "friendly" | "amigável" => {
                            brightness = Some(0.1);
                            emotion = Some(1.1);
                            tone = Some("friendly");
                        }
                        token @ ("confirmation-en"
                        | "dissatisfaction-hnn"
                        | "question-ah"
                        | "question-ei"
                        | "question-en"
                        | "question-oh"
                        | "question-yi"
                        | "surprise-ah"
                        | "surprise-oh"
                        | "surprise-wa"
                        | "surprise-yo") => {
                            sound = REACTIONS.iter().copied().find(|known| *known == token)
                        }
                        _ => {}
                    }
                    index += close + 1;
                    continue;
                }
            }
        }
        let start = index;
        while index < bytes.len() {
            if bytes[index] == b'[' && index > start {
                break;
            }
            index += 1;
            while index < bytes.len() && (bytes[index] & 0xC0) == 0x80 {
                index += 1;
            }
        }
        words.push_str(&text[start..index]);
    }
    flush(
        &mut words,
        &mut segments,
        base_speed,
        speed,
        emotion,
        volume_db,
        brightness,
        sound,
        tone,
        spell,
    );
    segments
}

/// The emotion the whole text asks for, if it asks for one. One tone carries a
/// read: an engine acts one emotion at a time, so the first tag names it and
/// the last tag before the end does not override it.
pub fn tone_of(segments: &[Segment]) -> Option<&'static str> {
    segments.iter().find_map(|segment| segment.tone)
}

/// The words without their tags, in order, for an engine that acts the emotion
/// instead of reading a tag.
pub fn plain_text(segments: &[Segment]) -> String {
    let mut text = String::new();
    for segment in segments {
        if segment.text.trim().is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(segment.text.trim());
    }
    text
}

#[cfg(test)]
mod tests;
