use super::*;

const NEWLINE: [&str; 6] = [
    "new line",
    "nova linha",
    "nueva línea",
    "nouvelle ligne",
    "neue zeile",
    "nuova riga",
];
const PARAGRAPH: [&str; 6] = [
    "new paragraph",
    "novo parágrafo",
    "nuevo párrafo",
    "nouveau paragraphe",
    "neuer absatz",
    "nuovo paragrafo",
];
const SCRATCH: [&str; 6] = [
    "scratch that",
    "apaga isso",
    "borra eso",
    "efface ça",
    "lösch das",
    "cancella quello",
];
const LIST: [&str; 6] = [
    "make it a list",
    "faz uma lista",
    "haz una lista",
    "fais une liste",
    "mach eine liste",
    "fai una lista",
];

const ORDINALS_EN: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
const ORDINALS_PT: [&str; 5] = ["primeiro", "segundo", "terceiro", "quarto", "quinto"];

pub(crate) fn auto_list(text: &str, language: &str) -> Option<String> {
    let base = language.split(['-', '_']).next().unwrap_or("");
    let markers: &[&str] = match base {
        "pt" => &ORDINALS_PT,
        "en" => &ORDINALS_EN,
        _ => return None,
    };
    let trimmed = text.trim();
    let ranges = words(trimmed);
    let mut starts: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if starts.len() >= markers.len() {
            break;
        }
        if trimmed[start..end].to_lowercase() != markers[starts.len()] {
            continue;
        }
        let after = trimmed[end..].trim_start();
        if !after.starts_with(',') {
            continue;
        }
        starts.push((start, trimmed.len() - after.len() + 1));
    }
    if starts.len() < 2 || starts[0].0 != 0 {
        return None;
    }
    let items: Vec<String> = starts
        .iter()
        .enumerate()
        .map(|(index, (_, from))| {
            let to = starts
                .get(index + 1)
                .map(|next| next.0)
                .unwrap_or(trimmed.len());
            trimmed[*from..to]
                .trim()
                .trim_end_matches([',', '.', ';'])
                .trim()
                .to_string()
        })
        .filter(|item| !item.is_empty())
        .map(|item| upper_first(&item))
        .collect();
    if items.len() < 2 {
        return None;
    }
    Some(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| format!("{}. {item}", index + 1))
            .collect::<Vec<String>>()
            .join(
                "
",
            ),
    )
}

#[derive(Clone, Copy)]
enum Command {
    Newline,
    Paragraph,
    Scratch,
    List,
}

pub(crate) fn apply_commands(text: &str, language: &str) -> (String, Vec<Change>) {
    let _ = language;
    let mut out = text.trim_end().to_string();
    let mut changes = Vec::new();
    for _ in 0..4 {
        let Some((rest, command)) = take(&out) else {
            break;
        };
        let before = out.clone();
        out = match command {
            Command::Newline => format!("{}\n", rest),
            Command::Paragraph => format!("{}\n\n", rest),
            Command::Scratch => drop_last_sentence(&rest),
            Command::List => as_list(&rest),
        };
        changes.push(Change::new("command", &before, &out));
    }
    (out, changes)
}

fn take(text: &str) -> Option<(String, Command)> {
    let trimmed = text.trim_end_matches(|character: char| {
        character.is_whitespace() || matches!(character, '.' | '!' | '?')
    });
    for (phrases, command) in [
        (NEWLINE, Command::Newline),
        (PARAGRAPH, Command::Paragraph),
        (SCRATCH, Command::Scratch),
        (LIST, Command::List),
    ] {
        for phrase in phrases {
            let count = phrase.split_whitespace().count();
            let Some((start, tail)) = tail_words(trimmed, count) else {
                continue;
            };
            if tail != phrase {
                continue;
            }
            let rest = trimmed[..start].trim_end_matches(|character: char| {
                character.is_whitespace() || matches!(character, ',' | ';' | ':' | '-')
            });
            return Some((rest.trim_end().to_string(), command));
        }
    }
    None
}

fn tail_words(text: &str, count: usize) -> Option<(usize, String)> {
    let ranges = words(text);
    if ranges.len() < count {
        return None;
    }
    let start = ranges[ranges.len() - count].0;
    Some((start, text[start..].to_lowercase()))
}

fn drop_last_sentence(text: &str) -> String {
    let trimmed = text.trim_end().trim_end_matches(['.', '!', '?']);
    let cut = trimmed
        .char_indices()
        .rev()
        .find(|(_, character)| matches!(character, '.' | '!' | '?' | '\n'))
        .map(|(at, _)| at + 1)
        .unwrap_or(0);
    trimmed[..cut].trim_end().to_string()
}

fn as_list(text: &str) -> String {
    let items: Vec<String> = text
        .split([',', ';'])
        .map(str::trim)
        .map(|item| {
            item.strip_prefix("and ")
                .or_else(|| item.strip_prefix("e "))
                .or_else(|| item.strip_prefix("y "))
                .unwrap_or(item)
                .trim()
        })
        .map(|item| item.trim_end_matches(['.', '!', '?']))
        .filter(|item| !item.is_empty())
        .map(upper_first)
        .collect();
    if items.len() < 2 {
        return text.to_string();
    }
    items
        .iter()
        .map(|item| format!("- {item}"))
        .collect::<Vec<String>>()
        .join("\n")
}

fn upper_first(text: &str) -> String {
    let mut characters = text.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spoken_new_line_starts_a_line() {
        assert_eq!(apply_commands("hello new line", "en").0, "hello\n");
        assert_eq!(apply_commands("olá nova linha", "pt").0, "olá\n");
    }

    #[test]
    fn a_spoken_paragraph_leaves_a_blank_line() {
        assert_eq!(apply_commands("hello new paragraph", "en").0, "hello\n\n");
    }

    #[test]
    fn scratch_that_drops_the_last_sentence() {
        assert_eq!(
            apply_commands("buy milk. send it today. scratch that", "en").0,
            "buy milk."
        );
        assert_eq!(apply_commands("send it. scratch that", "en").0, "");
    }

    #[test]
    fn a_list_command_splits_on_commas() {
        assert_eq!(
            apply_commands("buy milk, eggs, and bread. make it a list", "en").0,
            "- Buy milk\n- Eggs\n- Bread"
        );
    }

    #[test]
    fn a_list_command_needs_two_items() {
        assert_eq!(
            apply_commands("buy milk. make it a list", "en").0,
            "buy milk."
        );
    }

    #[test]
    fn the_command_word_is_never_left_in_the_text() {
        let (text, changes) = apply_commands("hello new line", "en");
        assert!(!text.to_lowercase().contains("new line"));
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].rule, "command");
    }

    #[test]
    fn a_sentence_without_a_command_is_left_alone() {
        let (text, changes) = apply_commands("Hello world.", "en");
        assert_eq!(text, "Hello world.");
        assert!(changes.is_empty());
    }

    #[test]
    fn a_spoken_enumeration_becomes_a_numbered_list() {
        assert_eq!(
            auto_list("first, buy milk, second, eggs", "en").unwrap(),
            "1. Buy milk
2. Eggs"
        );
        assert_eq!(
            auto_list("primeiro, comprar leite, segundo, ovos", "pt").unwrap(),
            "1. Comprar leite
2. Ovos"
        );
    }

    #[test]
    fn an_ordinal_that_is_not_a_list_stays_a_sentence() {
        assert!(auto_list("the second time was better", "en").is_none());
        assert!(auto_list("first, buy milk", "en").is_none());
        assert!(auto_list("first, buy milk, second, eggs", "fr").is_none());
    }

    #[test]
    fn a_command_inside_a_sentence_is_not_a_command() {
        assert_eq!(
            apply_commands("the new line is drawn", "en").0,
            "the new line is drawn"
        );
    }
}
