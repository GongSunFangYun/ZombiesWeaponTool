use super::lang::tr;
use crate::tfmt;
use std::path::{Component, Path, PathBuf};

pub const INVALID_MARK: &str = "# [无效/invalid]";
const LEGACY_INVALID_MARK: &str = "# [无效]";

#[derive(Debug)]
pub struct RouterItem {
    pub name: String,
    pub line: usize,
}

pub fn parse_router_yaml(text: &str) -> Result<Vec<RouterItem>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut items: Vec<RouterItem> = Vec::new();
    let mut saw_config = false;
    let mut in_config = false;
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_comment(raw.trim());
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("config:") {
            if saw_config {
                return Err(tfmt!("zwt.preset.error.duplicate_config", line_no));
            }
            saw_config = true;
            let rest = rest.trim();
            if rest.is_empty() {
                in_config = true;
            } else if rest.starts_with('[') {
                if !rest.ends_with(']') {
                    return Err(tfmt!("zwt.preset.error.inline_list_unclosed", line_no));
                }
                let inner = &rest[1..rest.len() - 1];
                for item in inner.split(',').map(clean) {
                    if !item.is_empty() {
                        items.push(RouterItem {
                            name: item,
                            line: idx,
                        });
                    }
                }
                in_config = false;
            } else {
                let item = clean(rest);
                if !item.is_empty() {
                    items.push(RouterItem {
                        name: item,
                        line: idx,
                    });
                }
                in_config = false;
            }
            continue;
        }
        if in_config {
            if let Some(item) = line.strip_prefix("- ") {
                let item = clean(item);
                if !item.is_empty() {
                    items.push(RouterItem {
                        name: item,
                        line: idx,
                    });
                }
            } else if line.starts_with('-') {
                let item = clean(line.trim_start_matches('-'));
                if !item.is_empty() {
                    items.push(RouterItem {
                        name: item,
                        line: idx,
                    });
                }
            } else {
                return Err(tfmt!("zwt.preset.error.non_list_item", line_no, line));
            }
        } else {
            return Err(tfmt!("zwt.preset.error.unrecognized_config", line_no, line));
        }
    }
    if items.is_empty() {
        return Err(tr("zwt.preset.error.empty").into());
    }
    Ok(items)
}

pub fn resolve_config_path(preset_path: &Path, configured_path: &str) -> PathBuf {
    let configured = PathBuf::from(configured_path.trim());
    let resolved = if configured.is_absolute() {
        configured
    } else {
        let base = preset_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        base.join(configured)
    };
    normalize_path(&resolved)
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let can_pop = matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                );
                if can_pop {
                    normalized.pop();
                } else if !normalized.has_root() {
                    normalized.push(component.as_os_str());
                }
            }
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                normalized.push(component.as_os_str());
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        normalized
    }
}

fn strip_comment(s: &str) -> &str {
    match s.find(" #") {
        Some(i) => s[..i].trim_end(),
        None => s,
    }
}

fn clean(s: &str) -> String {
    let s = s.trim();
    let unquoted = s
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .or_else(|| s.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')));
    unquoted.unwrap_or(s).to_string()
}

pub fn rewrite_with_markers(text: &str, invalid: &[(usize, String)]) -> String {
    use std::collections::HashMap;
    let map: HashMap<usize, &String> = invalid.iter().map(|(l, c)| (*l, c)).collect();
    let mut out: Vec<String> = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let t = raw.trim();
        if t.starts_with(INVALID_MARK) || t.starts_with(LEGACY_INVALID_MARK) {
            continue;
        }
        if let Some(comment) = map.get(&idx) {
            out.push((*comment).clone());
        }
        out.push(raw.to_string());
    }
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut result = out.join(eol);
    if text.ends_with('\n') {
        result.push_str(eol);
    }
    result
}
#[cfg(test)]
#[path = "../tests/test_router.rs"]
mod tests;
