use super::*;

pub(crate) fn config_path() -> PathBuf {
    crate::config::data_root().join("watch.json")
}

pub(crate) fn load() -> Result<WatchConfig, String> {
    let path = config_path();
    if !path.is_file() {
        return Ok(WatchConfig::default());
    }
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

pub(crate) fn save(config: &WatchConfig) -> Result<(), String> {
    let root = crate::config::data_root();
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    let path = config_path();
    let text = serde_json::to_string_pretty(config)
        .map_err(|error| format!("cannot encode the watch folders: {error}"))?;
    fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}
