use std::{
    collections::HashSet,
    path::{Component, Path, PathBuf},
};

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "CLOCK$", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
    "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn is_reserved_windows_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
}

fn dedupe_suffix(name: &str, counter: usize) -> String {
    let suffix = format!("~{}", counter);

    match name.rfind('.') {
        Some(index) if index > 0 => format!("{}{}{}", &name[..index], suffix, &name[index..]),
        _ => format!("{}{}", name, suffix),
    }
}

pub(crate) fn sanitize_path_component(name: &str) -> String {
    let mut chars: Vec<char> = name
        .chars()
        .map(|ch| match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ if ch.is_control() => '_',
            _ => ch,
        })
        .collect();

    let mut trailing_replacements = 0;
    while matches!(chars.last(), Some(' ' | '.')) {
        chars.pop();
        trailing_replacements += 1;
    }

    let mut sanitized: String = chars.into_iter().collect();
    sanitized.extend(std::iter::repeat('_').take(trailing_replacements));

    if sanitized.is_empty() {
        sanitized.push('_');
    }

    if is_reserved_windows_name(&sanitized) {
        sanitized.insert(0, '_');
    }

    sanitized
}

pub(crate) fn sanitize_relative_path(path: &Path) -> PathBuf {
    let mut sanitized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => {
                sanitized.push(sanitize_path_component(&part.to_string_lossy()));
            }
            Component::CurDir => sanitized.push("_"),
            Component::ParentDir => sanitized.push("__"),
            Component::RootDir => {}
            Component::Prefix(prefix) => {
                sanitized.push(sanitize_path_component(
                    &prefix.as_os_str().to_string_lossy(),
                ));
            }
        }
    }

    sanitized
}

pub(crate) fn uniquify_path_component(name: &str, used_names: &mut HashSet<String>) -> String {
    let sanitized = sanitize_path_component(name);
    if used_names.insert(sanitized.clone()) {
        return sanitized;
    }

    let mut counter = 1;
    loop {
        let candidate = dedupe_suffix(&sanitized, counter);
        if used_names.insert(candidate.clone()) {
            return candidate;
        }

        counter += 1;
    }
}
