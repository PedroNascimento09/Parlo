use super::*;

pub fn load(path: &Path) -> Result<Recipe, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let recipe: Recipe = serde_json::from_str(&text).map_err(|error| {
        format!(
            "{}: {error}; a recipe is a name and a list of steps",
            path.display()
        )
    })?;
    check(&recipe)?;
    Ok(recipe)
}

pub fn check(recipe: &Recipe) -> Result<(), String> {
    if recipe.name.trim().is_empty() {
        return Err("a recipe needs a name".to_string());
    }
    if recipe.steps.is_empty() {
        return Err(format!("recipe {} has no steps", recipe.name));
    }
    for (index, step) in recipe.steps.iter().enumerate() {
        let at = index + 1;
        if !KINDS.contains(&step.kind.as_str()) {
            return Err(format!(
                "step {at} of {} has kind {}, and a step is {}",
                recipe.name,
                step.kind,
                KINDS.join(", ")
            ));
        }
        if step.kind == "batch" {
            if step.folder.trim().is_empty() {
                return Err(format!(
                    "step {at} of {} batches a folder and names none",
                    recipe.name
                ));
            }
            if !SOURCES.contains(&step.step.as_str()) {
                return Err(format!(
                    "step {at} of {} batches {}, and a batch runs {} or {}",
                    recipe.name, step.step, SOURCES[0], SOURCES[1]
                ));
            }
            if !step.suffix.is_empty() && !step.suffix.starts_with('.') {
                return Err(format!(
                    "step {at} of {} has suffix {}, and a suffix starts with a dot",
                    recipe.name, step.suffix
                ));
            }
        } else if step.input.trim().is_empty() {
            return Err(format!(
                "step {at} of {} is {} and names no input",
                recipe.name, step.kind
            ));
        }
    }
    Ok(())
}
