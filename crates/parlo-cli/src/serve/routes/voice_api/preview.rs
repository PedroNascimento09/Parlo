use super::*;

pub(crate) fn preview(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    let id = ask
        .path
        .trim_start_matches("/v1/voices/")
        .trim_end_matches("/preview")
        .trim_matches('/');
    let Some(row) = voice_row(id) else {
        return respond_json(
            stream,
            "404 Not Found",
            &serde_json::json!({
                "detail": {
                    "status": "not_found",
                    "message": format!("there is no voice named {id}; ask for one of {}", voices_here()),
                    "param": "voice_id",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve);
    };
    let language = row["labels"]["language"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();
    let sentence = match language.as_str() {
        "pt" | "br" => "Olá, esta é a minha voz.",
        "es" => "Hola, esta es mi voz.",
        "fr" => "Bonjour, c'est ma voix.",
        "de" => "Hallo, das ist meine Stimme.",
        "it" => "Ciao, questa è la mia voce.",
        "nl" => "Hallo, dit is mijn stem.",
        "pl" => "Cześć, to mój głos.",
        "sv" => "Hej, det här är min röst.",
        "da" => "Hej, det her er min stemme.",
        "fi" => "Hei, tämä on ääneni.",
        "el" => "Γεια, αυτή είναι η φωνή μου.",
        "ro" => "Salut, aceasta este vocea mea.",
        "hu" => "Szia, ez az én hangom.",
        "tr" => "Merhaba, bu benim sesim.",
        "uk" => "Привіт, це мій голос.",
        "cs" => "Ahoj, toto je můj hlas.",
        "ca" => "Hola, aquesta és la meva veu.",
        "ru" => "Привет, это мой голос.",
        "ja" => "こんにちは、これは私の声です。",
        "zh" => "你好，这是我的声音。",
        "hi" => "नमस्ते, यह मेरी आवाज़ है।",
        _ => "Hello, this is my voice.",
    };
    if let Some(cached) = crate::voices::read_preview(id, &language) {
        return respond(stream, "200 OK", "audio/wav", &cached).map(|()| Flow::Serve);
    }
    let (pcm16, rate) = match session.speak_with_voice_reading(id, sentence, None, None) {
        Ok(speech) => speech,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &serde_json::json!({ "detail": { "status": "error", "message": error } })
                    .to_string(),
            )
            .map(|()| Flow::Serve)
        }
    };
    let wav = match encode_wav(&pcm16, rate) {
        Ok(wav) => wav,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &serde_json::json!({ "detail": { "status": "error", "message": error } })
                    .to_string(),
            )
            .map(|()| Flow::Serve)
        }
    };
    let _ = crate::voices::write_preview(id, &language, &wav);
    respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve)
}
