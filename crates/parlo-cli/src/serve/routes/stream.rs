// SPDX-License-Identifier: AGPL-3.0-only
use super::super::parameter;
use super::super::ws;
use super::super::{Flow, Session};
use crate::serve::http::Stream;

pub(crate) struct Listener<'a> {
    pub(crate) port: u16,
    pub(crate) session: &'a Session,
}

pub(crate) fn route(
    method: &str,
    path: &str,
    query: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    listener: Listener,
) -> Option<Result<Flow, String>> {
    if method == "GET" && path == "/v1/audio/transcriptions/stream" {
        let aec = matches!(parameter(query, "aec").as_str(), "1" | "true" | "on");
        return Some(ws::stream(
            stream,
            headers,
            token,
            &parameter(query, "t"),
            &parameter(query, "ticket"),
            &listener,
            aec,
        ));
    }
    None
}
