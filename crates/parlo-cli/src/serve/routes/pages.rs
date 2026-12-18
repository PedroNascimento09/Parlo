use super::super::http::{respond, Stream};
use super::super::{Flow, VERSION};

const INDEX: &str = include_str!("../../../web/dist/index.html");
const WINDOW_INDEX: &str = include_str!("../../../web/dist/window.html");
const STYLESHEET: &str = include_str!("../../../web/dist/app.css");
const SCRIPT: &str = include_str!("../../../web/dist/app.js");
const BOOT_SCRIPT: &str = include_str!("../../../web/dist/boot.js");
const WINDOW_SCRIPT: &str = include_str!("../../../web/dist/window.js");
const BRAND_WORDMARK: &[u8] = include_bytes!("../../../../../assets/parlo-wordmark.png");
const SURFACE_PATHS: [&str; 4] = ["/island", "/captions", "/live", "/meeting-pad"];

const SPOTLIGHT: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\" /><title>Parlo</title><link rel=\"icon\" href=\"data:,\" /></head><body style=\"margin:0;background:transparent\"><div style=\"position:fixed;inset:0;border:2px solid #2f6f9f;border-radius:6px;pointer-events:none\"></div></body></html>";

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
) -> Option<Result<Flow, String>> {
    let served = matches!(
        path,
        "/" | "/index.html"
            | "/app.css"
            | "/app.js"
            | "/boot.js"
            | "/window.js"
            | "/assets/parlo-wordmark.png"
            | "/spotlight"
    ) || SURFACE_PATHS.contains(&path);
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
        "/boot.js" => respond(
            stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            BOOT_SCRIPT.as_bytes(),
        ),
        "/window.js" => respond(
            stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            WINDOW_SCRIPT.as_bytes(),
        ),
        "/assets/parlo-wordmark.png" => respond(stream, "200 OK", "image/png", BRAND_WORDMARK),
        "/spotlight" => respond(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            SPOTLIGHT.as_bytes(),
        ),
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
        BRAND_WORDMARK, INDEX, SCRIPT, STYLESHEET, SURFACE_PATHS, WINDOW_INDEX, WINDOW_SCRIPT,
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
        assert!(!INDEX.contains("http://"));
        assert!(!INDEX.contains("https://"));
    }
}
