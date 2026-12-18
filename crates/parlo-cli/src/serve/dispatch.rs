use super::*;

fn public_route(method: &str, path: &str) -> bool {
    method == "GET"
        && matches!(
            path,
            "/" | "/index.html"
                | "/app.css"
                | "/app.js"
                | "/boot.js"
                | "/window.js"
                | "/assets/parlo-wordmark.png"
                | "/spotlight"
                | "/island"
                | "/captions"
                | "/live"
                | "/meeting-pad"
                | "/health"
                | "/.well-known/parlo"
        )
}

pub(super) fn handle(
    stream: &mut dyn Stream,
    token: &str,
    port: u16,
    session: &Session,
    started: Instant,
    share: Option<&Share>,
    remote: bool,
) -> Result<Flow, String> {
    let (head, body) = read_http(stream)?;
    let mut lines = head.lines();
    let request = lines.next().unwrap_or_default();
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let mut headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();

    let caller = auth::credential(&headers);
    let label = if share.is_some() {
        "share PIN".to_string()
    } else if let Some(label) = caller.as_deref().and_then(tokens::label) {
        label
    } else if caller
        .as_deref()
        .is_some_and(|value| auth::constant_time_eq(value, token))
    {
        "master".to_string()
    } else if remote {
        "none".to_string()
    } else {
        "local".to_string()
    };
    record::begin(method, path, &label, port);

    if let Some(share) = share {
        if !host_is_share(&headers, share.port) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"host must name this share port\"}",
            )
            .map(|()| Flow::Serve);
        }
        if !pin_attempt_allowed() {
            return respond_json(
                stream,
                "429 Too Many Requests",
                "{\"error\":\"too many wrong PINs; wait a minute\"}",
            )
            .map(|()| Flow::Serve);
        }
        if !pin_offered(&headers, query, &share.pin) {
            record_pin_failure();
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong PIN\"}")
                .map(|()| Flow::Serve);
        }
        clear_pin_failures();
        if !share_route(method, path) {
            return respond_json(
                stream,
                "403 Forbidden",
                "{\"error\":\"that route is not available in share mode\"}",
            )
            .map(|()| Flow::Serve);
        }
        headers.retain(|(name, _)| name != "authorization" && name != "x-parlo-token");
        headers.push(("authorization".to_string(), format!("Bearer {token}")));
    } else if remote {
        if !super::auth::token_attempt_allowed() {
            return respond_json(
                stream,
                "429 Too Many Requests",
                "{\"error\":\"too many wrong tokens; wait a minute\"}",
            )
            .map(|()| Flow::Serve);
        }
        if !authorised(&headers, token) {
            super::auth::record_token_failure();
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        super::auth::clear_token_failures();
    } else if !host_is_local(&headers) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"host must be the local address\"}",
        )
        .map(|()| Flow::Serve);
    } else if !public_route(method, path) && path != "/v1/audio/transcriptions/stream" {
        if !super::auth::token_attempt_allowed() {
            return respond_json(
                stream,
                "429 Too Many Requests",
                "{\"error\":\"too many wrong tokens; wait a minute\"}",
            )
            .map(|()| Flow::Serve);
        }
        if !authorised(&headers, token) {
            super::auth::record_token_failure();
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        super::auth::clear_token_failures();
    }

    if method == "POST" && !origin_allowed_for(&headers, port, share.is_some() || remote) {
        return respond_json(
            stream,
            "403 Forbidden",
            "{\"error\":\"origin is not the local app\"}",
        )
        .map(|()| Flow::Serve);
    }

    if let Some(answer) =
        routes::desktop::route(method, path, query, stream, &headers, token, &body)
    {
        return answer;
    }

    if let Some(answer) =
        routes::retention::route(method, path, query, stream, &headers, token, &body)
    {
        return answer;
    }

    if let Some(answer) = routes::meetings::route(method, path, stream, &headers, token) {
        return answer;
    }

    if let Some(answer) =
        routes::meeting_live::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) =
        routes::meeting_jobs::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::vocabulary::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) =
        routes::command::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) =
        routes::settings_style::route(method, path, stream, &headers, token, &body)
    {
        return answer;
    }

    if let Some(answer) = routes::licences::route(method, path, stream, &headers, token) {
        return answer;
    }

    if let Some(answer) = routes::profiles_history::route(
        &routes::profiles_history::Request {
            method,
            path,
            query,
            headers: &headers,
            token,
            body: &body,
            session,
        },
        stream,
    ) {
        return answer;
    }

    if let Some(answer) =
        routes::settings::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::dub::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) =
        routes::voice::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::dub_root::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) =
        routes::models::route_actions(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::update::route(method, path, stream, &headers, token) {
        return answer;
    }

    if let Some(answer) = routes::logs::route(method, path, stream, &headers, token) {
        return answer;
    }

    if let Some(answer) = routes::activity::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::voices::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::onboarding::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::api::route(
        method,
        path,
        stream,
        &headers,
        token,
        &body,
        &routes::api::Context {
            port,
            uptime: started.elapsed().as_secs(),
        },
    ) {
        return answer;
    }

    if let Some(answer) = routes::pages::route(method, path, stream) {
        return answer;
    }

    if let Some(answer) =
        routes::listen::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) =
        routes::diarize::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::clipboard::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if path == "/recovery" && (share.is_some() || remote) {
        return respond_json(
            stream,
            "403 Forbidden",
            "{\"error\":\"recovery is available only on this computer\"}",
        )
        .map(|()| Flow::Serve);
    }

    if let Some(answer) =
        routes::session_state::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = power::route(method, path, stream, &headers, token, &body, session) {
        return answer;
    }

    if let Some((status, payload)) =
        tools::handle(method, path, query, &body, authorised(&headers, token))
    {
        return respond_json(stream, status, &payload).map(|()| Flow::Serve);
    }

    if let Some(answer) = routes::stream::route(
        method,
        path,
        query,
        stream,
        &headers,
        token,
        routes::stream::Listener { port, session },
    ) {
        return answer;
    }

    if let Some(answer) = routes::pick::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::discovery::route(method, path, stream, session, started) {
        return answer;
    }

    if let Some(answer) = routes::models::route(method, path, stream, &headers, token, session) {
        return answer;
    }

    if let Some(answer) =
        routes::audio_api::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) = routes::voice_api::route(
        routes::voice_api::Ask {
            method,
            path,
            query,
        },
        stream,
        &headers,
        token,
        &body,
        session,
    ) {
        return answer;
    }

    if let Some(answer) = routes::media::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::mcp::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::batch::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::projects::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::story::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::watch::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::jobs::route(method, path, stream, &headers, token, &body) {
        return answer;
    }

    if let Some(answer) = routes::live::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) =
        routes::dictate::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    if let Some(answer) =
        routes::write::route(method, path, stream, &headers, token, &body, session)
    {
        return answer;
    }

    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}
