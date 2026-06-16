//! Pre-built picker constructors.

use std::path::Path;

use crate::item::PickerItem;
use crate::picker::Picker;

pub fn find_files(root: impl AsRef<Path>) -> Picker {
    let mut items = Vec::new();
    let root = root.as_ref();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path().strip_prefix(root).unwrap_or(entry.path());
        // Skip the root directory itself, which strips to an empty path.
        if path.as_os_str().is_empty() {
            continue;
        }
        let text = path.to_string_lossy().to_string();
        let icon = if entry.file_type().is_dir() {
            Some('📁')
        } else {
            Some('📄')
        };
        items.push(PickerItem {
            id: items.len(),
            text: text.clone(),
            display: text,
            preview: None,
            icon,
            kind: Some("file".to_string()),
        });
    }
    Picker::new(items)
}

pub fn buffers(buffers: &[(usize, String)]) -> Picker {
    let items = buffers
        .iter()
        .map(|(id, name)| PickerItem {
            id: *id,
            text: name.clone(),
            display: format!("{} {}", id, name),
            preview: None,
            icon: Some('📝'),
            kind: Some("buffer".to_string()),
        })
        .collect();
    Picker::new(items)
}

pub fn git_files(root: impl AsRef<Path>) -> Picker {
    let output = std::process::Command::new("git")
        .args(["-C", root.as_ref().to_str().unwrap_or("."), "ls-files"])
        .output()
        .ok();
    let mut items = Vec::new();
    if let Some(out) = output {
        let files = String::from_utf8_lossy(&out.stdout);
        for line in files.lines() {
            items.push(PickerItem {
                id: items.len(),
                text: line.to_string(),
                display: line.to_string(),
                preview: None,
                icon: Some('📄'),
                kind: Some("git".to_string()),
            });
        }
    }
    Picker::new(items)
}

pub fn oldfiles(paths: &[String]) -> Picker {
    let items = paths
        .iter()
        .enumerate()
        .map(|(i, p)| PickerItem {
            id: i,
            text: p.clone(),
            display: p.clone(),
            preview: None,
            icon: Some('🕐'),
            kind: Some("oldfile".to_string()),
        })
        .collect();
    Picker::new(items)
}
