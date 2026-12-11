use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Voice {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hello {
    pub protocol: u8,
    pub engine: String,
    #[serde(default)]
    pub voices: Vec<Voice>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub detail: Option<String>,
}
