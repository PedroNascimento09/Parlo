use super::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub engine: String,
    pub voice: String,
    pub speed: f32,
    #[serde(default)]
    pub instruction: String,
    #[serde(default)]
    pub language: String,
    pub at: u64,
}

impl Preset {
    pub fn value(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "engine": self.engine,
            "voice": self.voice,
            "speed": self.speed,
            "instruction": self.instruction,
            "language": self.language,
            "at": self.at,
        })
    }
}

pub fn presets() -> Vec<Preset> {
    let text = reading(&presets_path());
    serde_json::from_str::<Vec<Preset>>(&text).unwrap_or_default()
}

pub(crate) fn write_presets(list: &[Preset]) -> Result<(), String> {
    fs::create_dir_all(root())
        .map_err(|error| format!("could not make the voices folder: {error}"))?;
    let text = serde_json::to_string_pretty(list).map_err(|error| error.to_string())?;
    fs::write(presets_path(), text).map_err(|error| format!("could not keep the presets: {error}"))
}

pub(crate) fn slug(name: &str) -> String {
    let mut out = String::new();
    for character in name.trim().chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

pub fn create_preset(
    name: &str,
    voice: &str,
    speed: f32,
    instruction: &str,
    language: &str,
) -> Result<Preset, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a preset needs a name".to_string());
    }
    if name.chars().count() > 60 {
        return Err("a preset name is at most 60 characters".to_string());
    }
    if !(0.5..=2.0).contains(&speed) {
        return Err("a preset speed is between 0.5 and 2".to_string());
    }
    let instruction = instruction.trim();
    if instruction.chars().count() > 300 {
        return Err("a preset description is at most 300 characters".to_string());
    }
    let language = language.trim();
    if language.chars().count() > 20 {
        return Err("a preset language is at most 20 characters".to_string());
    }
    let Some(engine) = active() else {
        return Err("this build has no speech engine to keep a preset for".to_string());
    };
    let choice = crate::voice::resolve(engine.id, voice)?;
    let mut list = presets();
    if list
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        return Err(format!("there is already a preset named {name}"));
    }
    if list.len() >= PRESET_LIMIT {
        return Err(format!(
            "there are already {PRESET_LIMIT} presets; remove one first"
        ));
    }
    let base = slug(name);
    let mut id = base.clone();
    let mut count = 2;
    while list.iter().any(|preset| preset.id == id) {
        id = format!("{base}-{count}");
        count += 1;
    }
    let preset = Preset {
        id,
        name: name.to_string(),
        engine: engine.id.to_string(),
        voice: choice.model.id.to_string(),
        speed,
        instruction: instruction.to_string(),
        language: language.to_string(),
        at: now_seconds(),
    };
    list.push(preset.clone());
    write_presets(&list)?;
    Ok(preset)
}

pub fn remove_preset(id: &str) -> Result<bool, String> {
    let mut list = presets();
    let before = list.len();
    list.retain(|preset| preset.id != id);
    if list.len() == before {
        return Ok(false);
    }
    write_presets(&list)?;
    Ok(true)
}
