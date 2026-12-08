pub struct Segment {
    pub text: String,
    pub speed: Option<f32>,
    pub emotion: Option<f32>,
    pub volume_db: Option<f32>,
    pub brightness: Option<f32>,
    pub pause_ms: u32,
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

fn is_known(raw: &str) -> bool {
    KNOWN.contains(&raw.trim().to_ascii_lowercase().as_str())
}

pub fn parse(text: &str, base_speed: Option<f32>, base_emotion: Option<f32>) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    let mut words = String::new();
    let mut speed = base_speed.unwrap_or(1.0).clamp(0.5, 2.0);
    let mut emotion = base_emotion;
    let mut volume_db = 0.0f32;
    let mut brightness: Option<f32> = None;
    fn flush(
        words: &mut String,
        segments: &mut Vec<Segment>,
        base_speed: Option<f32>,
        speed: f32,
        emotion: Option<f32>,
        volume_db: f32,
        brightness: Option<f32>,
    ) {
        let text = words.trim().to_string();
        words.clear();
        if text.is_empty() {
            return;
        }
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
        });
    }
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'[' {
            if let Some(close) = text[index..].find(']') {
                let raw = &text[index + 1..index + close];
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
                    );
                    match tag.as_str() {
                        "whispering" | "whisper" | "sussurrando" | "sussurro" | "susurrando"
                        | "chuchotant" | "fluesternd" | "fluisterend" | "viskande"
                        | "hviskende" | "hitaen" | "szeptem" | "sepotem" | "fısıltıyla"
                        | "ψιθυριστά" | "шёпотом" | "пошепки" | "suttogva" | "xiuxiuejant" =>
                        {
                            speed = (speed * 0.85).clamp(0.5, 2.0);
                            emotion = Some(emotion.unwrap_or(0.5).min(0.5));
                            volume_db = -10.0;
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
                        }
                        "sad" | "triste" | "tristeza" | "melancholic" | "melancolico"
                        | "melancólico" | "traurig" | "verdrietig" | "ledsen" | "ked af det"
                        | "surullisesti" | "smutny" | "smutně" | "üzüntüyle" | "λυπημένος"
                        | "грустно" | "сумно" | "szomorúan" | "trist" => {
                            speed = (speed * 0.9).clamp(0.5, 2.0);
                            emotion = Some(0.2);
                        }
                        "calm" | "calmo" | "calma" | "tranquilo" | "calme" | "ruhig" | "lugn"
                        | "rolig" | "rauhasti" | "spokojnie" | "klidně" | "sakin sakin"
                        | "ήρεμος" | "спокойно" | "спокійно" | "nyugodtan" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            emotion = Some(0.45);
                        }
                        "angry" | "zangado" | "irritado" | "furioso" | "colere" | "en colere"
                        | "wutend" | "arrabbiato" | "boos" | "arg" | "vred" | "vihaisesti"
                        | "wsciekly" | "naštvaně" | "öfkeyle" | "θυμωμένος" | "зло" | "сердито"
                        | "dühösen" | "furios" | "enfadat" => {
                            speed = (speed * 1.05).clamp(0.5, 2.0);
                            emotion = Some(1.8);
                        }
                        "laughing" | "laugh" | "riso" | "rindo" | "riant" | "lachend"
                        | "risata" | "skrattande" | "grinende" | "nauraen" | "smiejac sie"
                        | "smějíc se" | "gülerek" | "γελώντας" | "смеясь" | "сміючись"
                        | "nevetve" | "râzând" | "rient" => {
                            emotion = Some(1.6);
                        }
                        "slow" | "devagar" | "lento" | "lenta" | "ralentando" | "lentement"
                        | "langsam" | "lentamente" | "langzaam" | "langsamt" | "langsomt"
                        | "hitaasti" | "wolno" | "pomalu" | "yavaşça" | "αργά" | "медленно"
                        | "повільно" | "lassan" | "încet" | "a poc a poc" => {
                            speed = (speed * 0.8).clamp(0.5, 2.0);
                        }
                        "fast" | "rapido" | "rápido" | "rapida" | "depressa" | "acelerando"
                        | "vite" | "schnell" | "velocemente" | "snel" | "snabbt" | "hurtigt"
                        | "nopeasti" | "szybko" | "rychle" | "hızlıca" | "γρήγορα" | "быстро"
                        | "швидко" | "gyorsan" | "repede" | "de pressa" => {
                            speed = (speed * 1.25).clamp(0.5, 2.0);
                        }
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
                        }),
                        "long pause" | "pausa longa" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 900,
                        }),
                        "short pause" | "pausa curta" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 200,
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
                        | "vzdech" => segments.push(Segment {
                            text: String::new(),
                            speed: None,
                            emotion: None,
                            volume_db: None,
                            brightness: None,
                            pause_ms: 300,
                        }),
                        "very slow" | "muito devagar" => {
                            speed = (speed * 0.7).clamp(0.5, 2.0);
                            brightness = Some(-0.1);
                        }
                        "warm" | "calorosa" => {
                            brightness = Some(-0.35);
                            emotion = Some(emotion.unwrap_or(0.9));
                        }
                        "bright" | "brilhante" => {
                            brightness = Some(0.35);
                            emotion = Some(emotion.unwrap_or(1.1));
                        }
                        "serious" | "séria" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            brightness = Some(-0.15);
                            emotion = Some(0.6);
                        }
                        "playful" | "brincalhona" => {
                            speed = (speed * 1.05).clamp(0.5, 2.0);
                            brightness = Some(0.2);
                            emotion = Some(1.4);
                        }
                        "surprised" | "surpreendida" => {
                            speed = (speed * 1.1).clamp(0.5, 2.0);
                            brightness = Some(0.15);
                            emotion = Some(1.5);
                        }
                        "tender" | "meiga" => {
                            speed = (speed * 0.9).clamp(0.5, 2.0);
                            brightness = Some(-0.3);
                            emotion = Some(0.4);
                            volume_db = -3.0;
                        }
                        "confident" | "confiante" => {
                            speed = (speed * 0.95).clamp(0.5, 2.0);
                            brightness = Some(0.1);
                            emotion = Some(1.1);
                        }
                        "dramatic" | "dramática" => {
                            speed = (speed * 0.85).clamp(0.5, 2.0);
                            brightness = Some(-0.1);
                            emotion = Some(1.4);
                        }
                        "tired" | "cansada" => {
                            speed = (speed * 0.85).clamp(0.5, 2.0);
                            brightness = Some(-0.2);
                            emotion = Some(0.2);
                            volume_db = -4.0;
                        }
                        "friendly" | "amigável" => {
                            brightness = Some(0.1);
                            emotion = Some(1.1);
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
    );
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_without_tags_is_one_segment() {
        let segments = parse("Bom dia.", None, None);
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, "Bom dia.");
        assert_eq!(segments[0].speed, None);
        assert_eq!(segments[0].emotion, None);
        assert_eq!(segments[0].pause_ms, 0);
    }

    #[test]
    fn a_tag_changes_the_following_words_and_is_not_spoken() {
        let segments = parse("[whispering] Bom dia. [calm] Boa tarde.", None, None);
        assert_eq!(segments.len(), 2);
        assert!(!segments[0].text.contains("whispering"));
        let speed = segments[0].speed.unwrap();
        assert!((0.84..=0.86).contains(&speed), "{speed}");
        assert_eq!(segments[0].emotion, Some(0.5));
        assert_eq!(segments[1].text, "Boa tarde.");
        assert_eq!(segments[1].emotion, Some(0.45));
    }

    #[test]
    fn a_pause_tag_becomes_silence() {
        let segments = parse("Olá [pause] Adeus.", None, None);
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].text, "Olá");
        assert_eq!(segments[1].pause_ms, 400);
        assert_eq!(segments[2].text, "Adeus.");
    }

    #[test]
    fn an_unknown_bracket_stays_as_text() {
        let segments = parse("Ver [1] a lista.", None, None);
        assert_eq!(segments.len(), 1);
        assert!(segments[0].text.contains("[1]"), "{}", segments[0].text);
    }

    #[test]
    fn tags_in_other_languages_direct_the_words_they_precede() {
        let segments = parse(
            "[urlando] Ciao. [ralentando] [fısıltıyla] Merhaba.",
            None,
            None,
        );
        assert_eq!(segments.len(), 2);
        assert!((1.1..=1.2).contains(&segments[0].speed.unwrap()));
        assert_eq!(segments[1].text, "Merhaba.");
        assert!((0.75..=0.82).contains(&segments[1].speed.unwrap()));
    }

    #[test]
    fn volume_tags_lift_and_lower_the_words_they_precede() {
        let segments = parse(
            "Normal. [louder] Alto. [quieter] Baixo. [normal] Outra vez.",
            None,
            None,
        );
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[0].volume_db, None);
        assert_eq!(segments[1].volume_db, Some(6.0));
        assert_eq!(segments[2].volume_db, Some(-6.0));
        assert_eq!(segments[3].volume_db, None);
    }

    #[test]
    fn whispering_and_shouting_carry_their_own_volume() {
        let segments = parse("[whispering] Baixo. [shouting] Alto.", None, None);
        assert_eq!(segments[0].volume_db, Some(-10.0));
        assert_eq!(segments[1].volume_db, Some(5.0));
    }

    #[test]
    fn tone_tags_carry_a_colour_and_a_level() {
        let segments = parse("[warm] Bom dia. [playful] Olá.", None, None);
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].brightness, Some(-0.35));
        assert_eq!(segments[0].emotion, Some(0.9));
        assert_eq!(segments[1].brightness, Some(0.2));
        assert_eq!(segments[1].emotion, Some(1.4));
    }

    #[test]
    fn pause_variants_have_their_own_length() {
        let segments = parse("[short pause] Um. [long pause] Dois.", None, None);
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[0].pause_ms, 200);
        assert_eq!(segments[2].pause_ms, 900);
    }

    #[test]
    fn a_base_pace_survives_a_tag() {
        let segments = parse("[slow] Devagar.", Some(1.2), None);
        assert_eq!(segments.len(), 1);
        let speed = segments[0].speed.unwrap();
        assert!((0.95..=0.97).contains(&speed), "{speed}");
    }
}
