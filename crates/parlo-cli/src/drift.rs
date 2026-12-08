// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::registry::{MODELS, PIPELINES, SYNTHESIS};

fn repo(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("{} could not be read: {error}", file.display()))
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let marker = format!("## {heading}");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("no {marker} section"));
    let rest = &text[start..];
    let end = rest[2..]
        .find("\n## ")
        .map(|offset| offset + 2)
        .unwrap_or(rest.len());
    &rest[..end]
}

fn rows(section: &str) -> Vec<Vec<String>> {
    section
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect::<Vec<String>>()
        })
        .filter(|cells| cells.iter().any(|cell| !cell.is_empty()))
        .filter(|cells| {
            !cells[0]
                .chars()
                .all(|character| character == '-' || character == ':')
        })
        .skip(1)
        .collect()
}

fn set(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|item| item.to_string()).collect()
}

fn features() -> BTreeMap<String, BTreeSet<String>> {
    let mut table: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for model in MODELS {
        table
            .entry(model.feature.to_string())
            .or_default()
            .insert(model.id.to_string());
    }
    table
}

fn inventory_features() -> BTreeMap<String, BTreeSet<String>> {
    rows(section(&repo("docs/FEATURES.md"), "Features"))
        .into_iter()
        .map(|cells| {
            let models = cells[1]
                .split(',')
                .map(|model| model.trim().to_string())
                .filter(|model| !model.is_empty())
                .collect();
            (cells[0].to_string(), models)
        })
        .collect()
}

fn engines() -> Vec<(String, String, BTreeSet<String>)> {
    SYNTHESIS
        .iter()
        .map(|engine| {
            (
                engine.id.to_string(),
                engine.licence.to_string(),
                set(engine.voices),
            )
        })
        .collect()
}

fn inventory_engines() -> Vec<(String, String, BTreeSet<String>)> {
    rows(section(&repo("docs/FEATURES.md"), "Synthesis engines"))
        .into_iter()
        .map(|cells| {
            let voices = cells[2]
                .split(',')
                .map(|voice| voice.trim().to_string())
                .filter(|voice| !voice.is_empty())
                .collect();
            (cells[0].to_string(), cells[1].to_string(), voices)
        })
        .collect()
}

fn pipelines() -> Vec<(String, String)> {
    PIPELINES
        .iter()
        .map(|pipeline| (pipeline.id.to_string(), pipeline.licence.to_string()))
        .collect()
}

fn inventory_pipelines() -> Vec<(String, String)> {
    rows(section(&repo("docs/FEATURES.md"), "Pipelines"))
        .into_iter()
        .map(|cells| (cells[0].to_string(), cells[1].to_string()))
        .collect()
}

fn voices() -> BTreeMap<String, String> {
    MODELS
        .iter()
        .filter(|model| model.kind == "voice")
        .map(|model| (model.id.to_string(), model.licence.to_string()))
        .collect()
}

fn inventory_voices() -> BTreeMap<String, String> {
    rows(section(&repo("docs/FEATURES.md"), "Voices"))
        .into_iter()
        .map(|cells| (cells[0].to_string(), cells[1].to_string()))
        .collect()
}

fn terms(text: &str) -> BTreeSet<&'static str> {
    let lower = text.to_ascii_lowercase();
    let mut found: BTreeSet<&'static str> = BTreeSet::new();
    for (marker, term) in [
        ("apache-2.0", "apache-2.0"),
        ("apache 2.0", "apache-2.0"),
        ("gpl-3.0-or-later", "gpl"),
        ("gpl-3.0", "gpl"),
        ("gpl", "gpl"),
        ("bsd-3-clause", "bsd-3-clause"),
        ("bsd-3", "bsd-3-clause"),
        ("cc by-nc-sa 4.0", "cc by-nc-sa 4.0"),
        ("cc-by-nc-4.0", "cc-by-nc-4.0"),
        ("cc by-nc 4.0", "cc-by-nc-4.0"),
        ("cc-by-4.0", "cc-by-4.0"),
        ("cc by 4.0", "cc-by-4.0"),
        ("lgpl", "lgpl"),
        ("agpl-3.0", "agpl-3.0"),
        ("vendor terms", "vendor terms"),
    ] {
        if lower.contains(marker) {
            found.insert(term);
        }
    }
    let tokens: Vec<&str> = lower
        .split(|character: char| !character.is_ascii_alphanumeric())
        .collect();
    if tokens.contains(&"mit") {
        found.insert("mit");
    }
    found
}

struct Item {
    labels: Vec<String>,
    terms: BTreeSet<&'static str>,
}

fn items() -> Vec<Item> {
    let mut items: Vec<Item> = SYNTHESIS
        .iter()
        .map(|engine| Item {
            labels: vec![
                engine.id.to_string(),
                engine.name.to_string().to_ascii_lowercase(),
            ],
            terms: terms(engine.licence),
        })
        .collect();
    items.extend(PIPELINES.iter().map(|pipeline| Item {
        labels: vec![
            pipeline.id.to_string(),
            pipeline.name.to_string().to_ascii_lowercase(),
        ],
        terms: terms(pipeline.licence),
    }));
    items
}

fn names(text: &str, label: &str) -> bool {
    let text = text.to_ascii_lowercase();
    let label = label.to_ascii_lowercase();
    let mut from = 0;
    while let Some(offset) = text[from..].find(&label) {
        let start = from + offset;
        let end = start + label.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        let boundary = |character: Option<char>| match character {
            Some(character) => {
                !character.is_alphanumeric()
                    && character != '/'
                    && character != '-'
                    && character != '_'
            }
            None => true,
        };
        if boundary(before) && boundary(after) {
            return true;
        }
        from = start + 1;
    }
    false
}

fn named_items(text: &str, items: &[Item]) -> Vec<usize> {
    let mut hits: Vec<usize> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if item.labels.iter().any(|label| names(text, label)) {
            hits.push(index);
        }
    }
    hits
}

fn clause_problems(text: &str, items: &[Item], document: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with('|') {
            continue;
        }
        for clause in line.split([',', ';', '.']) {
            let hits = named_items(clause, items);
            if hits.len() != 1 {
                continue;
            }
            let item = &items[hits[0]];
            for term in terms(clause) {
                if !item.terms.contains(term) {
                    problems.push(format!(
                        "{document} gives {} the licence term {term}",
                        item.labels[0]
                    ));
                }
            }
        }
    }
    problems
}

fn table_problems(text: &str, items: &[Item], document: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('|')
            || line
                .chars()
                .all(|character| character == '|' || character == '-')
        {
            continue;
        }
        let hits = named_items(line, items);
        if hits.len() != 1 {
            continue;
        }
        let item = &items[hits[0]];
        for term in terms(line) {
            if !item.terms.contains(term) {
                problems.push(format!(
                    "{document} gives {} the licence term {term}",
                    item.labels[0]
                ));
            }
        }
    }
    problems
}

fn document_problems(text: &str, document: &str) -> Vec<String> {
    let items = items();
    let mut problems = table_problems(text, &items, document);
    problems.extend(clause_problems(text, &items, document));
    problems
}

#[test]
fn every_version_has_its_release_notes_and_its_manifest_entry() {
    let version = env!("CARGO_PKG_VERSION");
    let notes = repo(&format!("docs/releases/v{version}.md"));
    assert!(
        notes.contains(version),
        "docs/releases/v{version}.md does not name {version}"
    );
    assert!(repo("Cargo.toml").contains(&format!("version = \"{version}\"")));
}

#[test]
fn the_inventory_lists_every_feature_with_the_models_that_serve_it() {
    let code = features();
    let inventory = inventory_features();
    assert_eq!(
        inventory, code,
        "docs/FEATURES.md and the registry disagree about which models serve which feature"
    );
}

#[test]
fn the_inventory_lists_every_synthesis_engine_voice_and_licence() {
    let code = engines();
    let inventory = inventory_engines();
    assert_eq!(
        inventory, code,
        "docs/FEATURES.md and the synthesis registry disagree"
    );
    for engine in SYNTHESIS {
        assert!(
            !engine.licence.trim().is_empty(),
            "{} names no licence",
            engine.id
        );
    }
}

#[test]
fn the_inventory_lists_every_pipeline_with_its_licence() {
    assert_eq!(
        inventory_pipelines(),
        pipelines(),
        "docs/FEATURES.md and the pipeline registry disagree"
    );
}

#[test]
fn the_inventory_lists_every_voice_with_its_licence() {
    assert_eq!(
        inventory_voices(),
        voices(),
        "docs/FEATURES.md and the voice catalogue disagree"
    );
}

#[test]
fn the_engine_table_in_the_engines_page_carries_the_registry_licence() {
    let page = repo("docs/ENGINES.md");
    let table = section(&page, "Speech synthesis engines");
    let rows = rows(table);
    let mut problems: Vec<String> = Vec::new();
    for engine in SYNTHESIS {
        match rows
            .iter()
            .find(|cells| cells[0].trim_matches('`') == engine.id)
        {
            Some(cells) if cells[1].eq_ignore_ascii_case(engine.licence) => {}
            Some(cells) => problems.push(format!(
                "docs/ENGINES.md gives {} the licence {} where the registry says {}",
                engine.id, cells[1], engine.licence
            )),
            None => problems.push(format!(
                "docs/ENGINES.md has no licence row for {}",
                engine.id
            )),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_engine_table_in_the_engines_page_lists_no_engine_the_code_lacks() {
    let page = repo("docs/ENGINES.md");
    let table = section(&page, "Speech synthesis engines");
    let missing: Vec<String> = rows(table)
        .into_iter()
        .filter(|cells| {
            !SYNTHESIS
                .iter()
                .any(|engine| engine.id == cells[0].trim_matches('`'))
        })
        .map(|cells| {
            format!(
                "docs/ENGINES.md names {} and no engine declares it",
                cells[0]
            )
        })
        .collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn the_pipeline_table_in_the_engines_page_carries_the_registry_licence() {
    let page = repo("docs/ENGINES.md");
    let mut problems: Vec<String> = Vec::new();
    let table = rows(section(&page, "Engines and licenses"));
    for pipeline in PIPELINES {
        let found = table
            .iter()
            .find(|cells| cells[0].trim_matches('`') == pipeline.id);
        match found {
            Some(cells) if cells[3].eq_ignore_ascii_case(pipeline.licence) => {}
            Some(cells) => problems.push(format!(
                "docs/ENGINES.md gives {} the licence {} where the registry says {}",
                pipeline.id, cells[3], pipeline.licence
            )),
            None => problems.push(format!(
                "docs/ENGINES.md has no licence row for {}",
                pipeline.id
            )),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn no_document_attaches_a_licence_the_code_does_not_give() {
    let mut problems: Vec<String> = Vec::new();
    for document in ["README.md", "docs/ENGINES.md", "docs/LICENSES.md"] {
        problems.extend(document_problems(&repo(document), document));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_document_that_gives_an_engine_the_wrong_licence_is_caught() {
    let page = "| `echo` | Development only | Any | MIT | Tests |\n\nThe echo engine is MIT.\n\nThe sherpa engine is Apache-2.0.\n";
    let problems = document_problems(page, "a page");
    assert_eq!(
        problems,
        vec![
            "a page gives echo the licence term mit".to_string(),
            "a page gives echo the licence term mit".to_string(),
        ]
    );
    let fixed = page.replace("MIT", "Apache-2.0");
    assert!(!document_problems(&fixed, "a page")
        .iter()
        .any(|problem| problem.contains("echo")));
}
