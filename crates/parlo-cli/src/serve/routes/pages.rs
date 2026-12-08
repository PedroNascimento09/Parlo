use super::super::http::{respond, Stream};
use super::super::{Flow, VERSION};

const INDEX: &str = include_str!("../../../web/dist/index.html");
const WINDOW_INDEX: &str = include_str!("../../../web/dist/window.html");
const STYLESHEET: &str = include_str!("../../../web/dist/app.css");
const SCRIPT: &str = include_str!("../../../web/dist/app.js");
const WINDOW_SCRIPT: &str = include_str!("../../../web/dist/window.js");
const BRAND_WORDMARK: &[u8] = include_bytes!("../../../../../assets/parlo-wordmark.png");
const APP_IMAGES: [(&str, &[u8]); 7] = [
    (
        "/assets/app/read.webp",
        include_bytes!("../../../../../assets/app/read.webp"),
    ),
    (
        "/assets/app/voices.webp",
        include_bytes!("../../../../../assets/app/voices.webp"),
    ),
    (
        "/assets/app/translate.webp",
        include_bytes!("../../../../../assets/app/translate.webp"),
    ),
    (
        "/assets/app/audiobooks.webp",
        include_bytes!("../../../../../assets/app/audiobooks.webp"),
    ),
    (
        "/assets/app/dialogue.webp",
        include_bytes!("../../../../../assets/app/dialogue.webp"),
    ),
    (
        "/assets/app/dubbing.webp",
        include_bytes!("../../../../../assets/app/dubbing.webp"),
    ),
    (
        "/assets/app/meetings.webp",
        include_bytes!("../../../../../assets/app/meetings.webp"),
    ),
];
const SURFACE_PATHS: [&str; 4] = ["/island", "/captions", "/live", "/meeting-pad"];

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
) -> Option<Result<Flow, String>> {
    let served = matches!(
        path,
        "/" | "/index.html" | "/app.css" | "/app.js" | "/window.js" | "/assets/parlo-wordmark.png"
    ) || SURFACE_PATHS.contains(&path)
        || APP_IMAGES.iter().any(|(asset, _)| *asset == path);
    if method != "GET" || !served {
        return None;
    }
    Some(serve(path, stream))
}

fn page(source: &str) -> String {
    source.replace("__PARLO_VERSION__", VERSION)
}

fn serve(path: &str, stream: &mut dyn Stream) -> Result<Flow, String> {
    let answer = match path {
        "/app.css" => respond(
            stream,
            "200 OK",
            "text/css; charset=utf-8",
            STYLESHEET.as_bytes(),
        ),
        "/app.js" => respond(
            stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            SCRIPT.as_bytes(),
        ),
        "/window.js" => respond(
            stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            WINDOW_SCRIPT.as_bytes(),
        ),
        "/assets/parlo-wordmark.png" => respond(stream, "200 OK", "image/png", BRAND_WORDMARK),
        _ if path.starts_with("/assets/app/") => {
            let image = APP_IMAGES
                .iter()
                .find(|(asset, _)| *asset == path)
                .map(|(_, bytes)| *bytes)
                .ok_or("unknown image")?;
            respond(stream, "200 OK", "image/webp", image)
        }
        _ if SURFACE_PATHS.contains(&path) => {
            let window = page(WINDOW_INDEX);
            respond(
                stream,
                "200 OK",
                "text/html; charset=utf-8",
                window.as_bytes(),
            )
        }
        _ => {
            let app = page(INDEX);
            respond(stream, "200 OK", "text/html; charset=utf-8", app.as_bytes())
        }
    };
    answer.map(|()| Flow::Serve)
}

#[cfg(test)]
mod tests {
    use super::{
        APP_IMAGES, BRAND_WORDMARK, INDEX, SCRIPT, STYLESHEET, SURFACE_PATHS, WINDOW_INDEX,
        WINDOW_SCRIPT,
    };

    #[test]
    fn built_assets_are_served() {
        assert!(INDEX.contains("/app.css?v=") && INDEX.contains("/app.js?v="));
        assert!(WINDOW_INDEX.contains("/window.js?v=") && !WINDOW_INDEX.contains("/app.js?v="));
        assert!(STYLESHEET.contains("--bg"));
        assert!(SCRIPT.contains("x-parlo-token"));
        assert!(WINDOW_SCRIPT.contains("parloBegin"));
        assert!(SURFACE_PATHS.contains(&"/island"));
        assert!(
            BRAND_WORDMARK.starts_with(&[0x89, b'P', b'N', b'G']) && BRAND_WORDMARK.len() > 1000
        );
        assert!(APP_IMAGES.iter().all(|(path, bytes)| {
            path.starts_with("/assets/app/")
                && bytes.len() > 8000
                && &bytes[..4] == b"RIFF"
                && &bytes[8..12] == b"WEBP"
        }));
        assert!(SCRIPT.contains("/assets/app/read.webp"));
        assert!(!INDEX.contains("http://"));
        assert!(!INDEX.contains("https://"));
    }
}
