// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{Flow, Session};

pub(crate) fn get_settings(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    respond_json(stream, "200 OK", &session.as_json()).map(|()| Flow::Serve)
}
