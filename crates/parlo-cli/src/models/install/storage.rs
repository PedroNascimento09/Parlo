use std::fs;
use std::path::Path;

pub(crate) fn directory_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            total += directory_bytes(&entry.path());
        } else {
            total += metadata.len();
        }
    }
    total
}

pub(crate) fn copy_tree(from: &Path, to: &Path) -> Result<u64, String> {
    fs::create_dir_all(to)
        .map_err(|error| format!("{} could not be created: {error}", to.display()))?;
    let entries = fs::read_dir(from)
        .map_err(|error| format!("{} could not be read: {error}", from.display()))?;
    let mut copied = 0;
    for entry in entries.flatten() {
        let source = entry.path();
        let destination = to.join(entry.file_name());
        if source.is_dir() {
            copied += copy_tree(&source, &destination)?;
        } else {
            fs::copy(&source, &destination)
                .map_err(|error| format!("{} could not be copied: {error}", source.display()))?;
            copied += fs::metadata(&destination)
                .map(|meta| meta.len())
                .unwrap_or(0);
        }
    }
    Ok(copied)
}

pub(crate) fn same_tree(left: &Path, right: &Path) -> bool {
    let Ok(entries) = fs::read_dir(left) else {
        return false;
    };
    for entry in entries.flatten() {
        let source = entry.path();
        let target = right.join(entry.file_name());
        if source.is_dir() {
            if !target.is_dir() || !same_tree(&source, &target) {
                return false;
            }
        } else if !same_file(&source, &target) {
            return false;
        }
    }
    true
}

pub(crate) fn same_file(left: &Path, right: &Path) -> bool {
    use std::io::Read;

    let (Ok(here), Ok(there)) = (fs::metadata(left), fs::metadata(right)) else {
        return false;
    };
    if !there.is_file() || here.len() == 0 || here.len() != there.len() {
        return false;
    }
    let (Ok(mut one), Ok(mut other)) = (fs::File::open(left), fs::File::open(right)) else {
        return false;
    };
    let mut first = [0u8; 64 * 1024];
    let mut second = [0u8; 64 * 1024];
    loop {
        let read_one = match one.read(&mut first) {
            Ok(count) => count,
            Err(_) => return false,
        };
        let read_two = match other.read(&mut second) {
            Ok(count) => count,
            Err(_) => return false,
        };
        if read_one != read_two {
            return false;
        }
        if read_one == 0 {
            return true;
        }
        if first[..read_one] != second[..read_two] {
            return false;
        }
    }
}
