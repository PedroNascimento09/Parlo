// SPDX-License-Identifier: AGPL-3.0-only
//! A project is a list of files with their hashes, saved as one `.parlo` file.
//!
//! Nothing is copied by adding a file: the project remembers where it is and
//! what it hashed to, so opening it later says which files moved and which
//! changed. Exporting copies the files beside the manifest, so a project travels
//! as a folder and is still readable without this build.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::provenance;

pub const SUFFIX: &str = ".parlo";
const MAX_NAME: usize = 64;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Entry {
    pub path: String,
    pub role: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Project {
    pub name: String,
    pub created: u64,
    pub updated: u64,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub path: String,
    pub problem: &'static str,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub fn default_folder() -> PathBuf {
    parlo_core::settings::data_root().join("projects")
}

/// The project new dictations are filed under, kept beside the settings.
pub fn active_file() -> PathBuf {
    parlo_core::settings::data_root().join("active_project")
}

pub fn active() -> String {
    fs::read_to_string(active_file())
        .map(|name| name.trim().to_string())
        .unwrap_or_default()
}

pub fn set_active(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        match fs::remove_file(active_file()) {
            Ok(()) => return Ok(String::new()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
            Err(error) => {
                return Err(format!("cannot clear the active project: {error}"));
            }
        }
    }
    let path = file_in(&folder(), name)?;
    if !path.is_file() {
        return Err(format!("there is no project named {name}"));
    }
    if let Some(parent) = active_file().parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    fs::write(active_file(), name)
        .map_err(|error| format!("cannot remember the active project: {error}"))?;
    Ok(name.to_string())
}

pub fn folder() -> PathBuf {
    if let Ok(value) = std::env::var("PARLO_PROJECTS") {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    default_folder()
}

fn file_in(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a project needs a name".to_string());
    }
    if name.chars().count() > MAX_NAME {
        return Err(format!("a project name is at most {MAX_NAME} characters"));
    }
    if !name
        .chars()
        .all(|character| character.is_alphanumeric() || matches!(character, '-' | '_' | ' ' | '.'))
    {
        return Err(
            "a project name is letters, digits, spaces, dots, dashes and underscores".to_string(),
        );
    }
    Ok(folder.join(format!("{name}{SUFFIX}")))
}

pub fn list_in(folder: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(names),
        Err(error) => return Err(format!("cannot read {}: {error}", folder.display())),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("parlo") {
            if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

pub fn create_in(folder: &Path, name: &str) -> Result<Project, String> {
    let path = file_in(folder, name)?;
    if path.exists() {
        return Err(format!("there is already a project named {}", name.trim()));
    }
    fs::create_dir_all(folder)
        .map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
    let project = Project {
        name: name.trim().to_string(),
        created: now(),
        updated: now(),
        notes: None,
        entries: Vec::new(),
    };
    save_at(&path, &project)?;
    Ok(project)
}

pub fn open_in(folder: &Path, name: &str) -> Result<Project, String> {
    let path = file_in(folder, name)?;
    let body = fs::read(&path)
        .map_err(|error| format!("there is no project named {}: {error}", name.trim()))?;
    serde_json::from_slice(&body)
        .map_err(|error| format!("{} is not a project: {error}", path.display()))
}

fn save_at(path: &Path, project: &Project) -> Result<(), String> {
    let body = serde_json::to_vec_pretty(project).map_err(|error| error.to_string())?;
    fs::write(path, body).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn save_in(folder: &Path, project: &mut Project) -> Result<(), String> {
    project.updated = now();
    let path = file_in(folder, &project.name)?;
    save_at(&path, project)
}

pub fn add_in(
    folder: &Path,
    name: &str,
    file: &Path,
    role: &str,
    notes: Option<&str>,
) -> Result<Project, String> {
    let mut project = open_in(folder, name)?;
    let meta = fs::metadata(file)
        .map_err(|error| format!("there is no file at {}: {error}", file.display()))?;
    if !meta.is_file() {
        return Err(format!("{} is not a file", file.display()));
    }
    let entry = Entry {
        path: file.to_string_lossy().to_string(),
        role: if role.trim().is_empty() {
            "audio".to_string()
        } else {
            role.trim().to_string()
        },
        bytes: meta.len(),
        sha256: provenance::digest(file)?,
    };
    project.entries.retain(|kept| kept.path != entry.path);
    project.entries.push(entry);
    if let Some(note) = notes {
        project.notes = Some(note.to_string());
    }
    save_in(folder, &mut project)?;
    Ok(project)
}

pub fn remove_in(folder: &Path, name: &str, file: &Path) -> Result<Project, String> {
    let mut project = open_in(folder, name)?;
    let path = file.to_string_lossy().to_string();
    let before = project.entries.len();
    project.entries.retain(|kept| kept.path != path);
    if project.entries.len() == before {
        return Err(format!("{} is not part of {}", path, project.name));
    }
    save_in(folder, &mut project)?;
    Ok(project)
}

pub fn problems_in(folder: &Path, name: &str) -> Result<Vec<Problem>, String> {
    let project = open_in(folder, name)?;
    let mut problems = Vec::new();
    for entry in &project.entries {
        let path = PathBuf::from(&entry.path);
        if !path.is_file() {
            problems.push(Problem {
                path: entry.path.clone(),
                problem: "missing",
            });
            continue;
        }
        match provenance::digest(&path) {
            Ok(digest) if digest == entry.sha256 => {}
            Ok(_) => problems.push(Problem {
                path: entry.path.clone(),
                problem: "changed",
            }),
            Err(_) => problems.push(Problem {
                path: entry.path.clone(),
                problem: "unreadable",
            }),
        }
    }
    Ok(problems)
}

/// Copies the manifest and every file beside it into `to`, which becomes one
/// folder that can be moved or zipped. A file that is missing is named, not
/// skipped in silence.
pub fn export_in(folder: &Path, name: &str, to: &Path) -> Result<Project, String> {
    let mut project = open_in(folder, name)?;
    fs::create_dir_all(to).map_err(|error| format!("cannot make {}: {error}", to.display()))?;
    let mut exported = Vec::with_capacity(project.entries.len());
    for entry in &project.entries {
        let from = PathBuf::from(&entry.path);
        let Some(file_name) = from.file_name() else {
            return Err(format!("{} has no file name to export", entry.path));
        };
        let into = to.join(file_name);
        fs::copy(&from, &into).map_err(|error| {
            format!(
                "cannot copy {} into {}: {error}",
                from.display(),
                to.display()
            )
        })?;
        exported.push(Entry {
            path: into.to_string_lossy().to_string(),
            role: entry.role.clone(),
            bytes: entry.bytes,
            sha256: entry.sha256.clone(),
        });
    }
    project.entries = exported;
    project.updated = now();
    save_at(&to.join(format!("{}{SUFFIX}", project.name)), &project)?;
    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> PathBuf {
        let stamp = now();
        let folder =
            std::env::temp_dir().join(format!("parlo-project-{stamp}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        folder
    }

    #[test]
    fn a_project_remembers_what_it_holds_and_notices_a_change() {
        let folder = scratch();
        let audio = folder.join("take.wav");
        fs::write(&audio, b"RIFF-stub").expect("a file to remember");
        create_in(&folder, "chapter one").expect("a project");
        let project = add_in(&folder, "chapter one", &audio, "audio", Some("read once"))
            .expect("an added file");
        assert_eq!(project.entries.len(), 1);
        assert_eq!(project.notes.as_deref(), Some("read once"));
        assert!(problems_in(&folder, "chapter one")
            .expect("a check")
            .is_empty());
        fs::write(&audio, b"RIFF-other").expect("a changed file");
        let problems = problems_in(&folder, "chapter one").expect("a check");
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].problem, "changed");
        fs::remove_file(&audio).expect("gone");
        let problems = problems_in(&folder, "chapter one").expect("a check");
        assert_eq!(problems[0].problem, "missing");
        assert!(
            create_in(&folder, "chapter one").is_err(),
            "a name is not reused"
        );
        assert!(
            create_in(&folder, "../escape").is_err(),
            "a name stays inside the folder"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
