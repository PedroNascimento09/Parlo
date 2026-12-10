use super::super::auth::authorised;
use super::super::http::{error_json, respond_json};
use super::super::Flow;
use crate::serve::http::Stream;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Option<Result<Flow, String>> {
    if path != "/licences" && !path.starts_with("/licences/") {
        return None;
    }
    Some(handle(method, path, stream, headers, token))
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    if method == "GET" && path == "/licences" {
        let config = crate::config::load();
        let rows: Vec<serde_json::Value> = crate::registry::SYNTHESIS
            .iter()
            .map(|engine| {
                let receipt = config.acceptances.get(engine.id);
                serde_json::json!({
                    "id": engine.id,
                    "name": engine.name,
                    "licence": engine.licence,
                    "commercial": engine.commercial,
                    "cloning": engine.cloning(),
                    "accepted": crate::licence::accepted_in(&config, engine),
                    "accepted_at": receipt.map(|receipt| receipt.accepted_at),
                    "switch": crate::licence::switch_on_in(&config, engine.id),
                    "tune": engine.tune.map(|tune| serde_json::json!({
                        "base": tune.base,
                        "version": tune.version,
                        "licence": tune.licence,
                    })),
                })
            })
            .collect();
        // Models that carry their own non commercial terms with no engine of
        // their own (NLLB-200) live here too, so the Licences page can list
        // every term the download asks for, and withdraw its receipt.
        let mut rows = rows;
        for model in crate::registry::MODELS.iter().filter(|model| {
            crate::registry::engine_of(model.id).is_none()
                && crate::registry::non_commercial(model.id)
        }) {
            let receipt = config.acceptances.get(model.id);
            rows.push(serde_json::json!({
                "id": model.id,
                "name": model.name,
                "kind": "model",
                "licence": model.licence,
                "commercial": false,
                "cloning": false,
                "accepted": crate::licence::accepted_model_in(&config, model.id),
                "accepted_at": receipt.map(|receipt| receipt.accepted_at),
                "switch": false,
                "tune": null,
            }));
        }
        let body = serde_json::json!({ "licences": rows }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    if method == "GET" && path.starts_with("/licences/") {
        let id = path.trim_start_matches("/licences/").trim_end_matches('/');
        let Some(document) = crate::licence::document(id) else {
            return respond_json(stream, "404 Not Found", &error_json("no such licence"))
                .map(|()| Flow::Serve);
        };
        return respond_json(stream, "200 OK", &document.to_string()).map(|()| Flow::Serve);
    }
    if method == "DELETE" && path.starts_with("/licences/") {
        let id = path.trim_start_matches("/licences/").trim_end_matches('/');
        if crate::licence::document(id).is_none() {
            return respond_json(stream, "404 Not Found", &error_json("no such licence"))
                .map(|()| Flow::Serve);
        }
        let mut config = crate::config::load();
        let removed = config.acceptances.remove(id).is_some();
        if crate::registry::engine(id).is_some() {
            config.switches.insert(id.to_string(), false);
        }
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("the receipt was not withdrawn: {error}")),
            )
            .map(|()| Flow::Serve);
        }
        let body = serde_json::json!({ "removed": removed, "id": id, "switch": false }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    respond_json(stream, "404 Not Found", &error_json("not found")).map(|()| Flow::Serve)
}
