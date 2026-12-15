use serde::{Deserialize, Serialize};
use slint::{Image, ModelRc, VecModel};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{AssetItem, MainWindow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcePrefix {
    pub prefix: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceManifest {
    pub prefixes: Vec<ResourcePrefix>,
}

impl ResourceManifest {
    pub fn qrc_path(project_dir: &Path) -> PathBuf {
        project_dir.join("resources.qrc")
    }

    pub fn load_or_scan(project_dir: &Path) -> Self {
        let qrc = Self::qrc_path(project_dir);
        if let Ok(xml) = std::fs::read_to_string(&qrc) {
            let parsed = parse_qrc_xml(&xml);
            if !parsed.prefixes.is_empty() {
                return parsed;
            }
        }
        scan_assets_as_manifest(project_dir)
    }

    pub fn save_qrc(&self, project_dir: &Path) -> std::io::Result<()> {
        let mut out = String::from("<RCC>\n");
        for grp in &self.prefixes {
            out.push_str(&format!("  <qresource prefix=\"{}\">\n", escape_xml(&grp.prefix)));
            for f in &grp.files {
                out.push_str(&format!("    <file>{}</file>\n", escape_xml(f)));
            }
            out.push_str("  </qresource>\n");
        }
        out.push_str("</RCC>\n");
        std::fs::write(Self::qrc_path(project_dir), out)
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn parse_qrc_xml(xml: &str) -> ResourceManifest {
    let mut manifest = ResourceManifest::default();
    let mut current_prefix: Option<ResourcePrefix> = None;

    for raw in xml.lines() {
        let line = raw.trim();
        if let Some(rest) = line.strip_prefix("<qresource") {
            let prefix = if let Some(idx) = rest.find("prefix=\"") {
                let after = &rest[idx + 8..];
                after.split('"').next().unwrap_or("/").to_string()
            } else {
                "/".to_string()
            };
            current_prefix = Some(ResourcePrefix {
                prefix,
                files: Vec::new(),
            });
        } else if line.starts_with("</qresource>") {
            if let Some(grp) = current_prefix.take() {
                manifest.prefixes.push(grp);
            }
        } else if let Some(after_open) = line.strip_prefix("<file>") {
            if let Some(path) = after_open.strip_suffix("</file>") {
                if let Some(grp) = current_prefix.as_mut() {
                    grp.files.push(path.trim().to_string());
                }
            }
        }
    }
    if let Some(grp) = current_prefix.take() {
        manifest.prefixes.push(grp);
    }
    manifest
}

pub fn scan_assets_as_manifest(project_dir: &Path) -> ResourceManifest {
    let mut by_prefix: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let assets_dir = project_dir.join("assets");
    if assets_dir.exists() {
        collect_dir_assets(project_dir, &assets_dir, &mut by_prefix);
    }
    if let Ok(entries) = std::fs::read_dir(project_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() && is_resource_file(&p) {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    by_prefix.entry("/".to_string()).or_default().push(name.to_string());
                }
            }
        }
    }
    let prefixes = by_prefix
        .into_iter()
        .map(|(prefix, mut files)| {
            files.sort();
            files.dedup();
            ResourcePrefix { prefix, files }
        })
        .collect();
    ResourceManifest { prefixes }
}

fn collect_dir_assets(
    project_dir: &Path,
    dir: &Path,
    by_prefix: &mut BTreeMap<String, Vec<String>>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_dir_assets(project_dir, &p, by_prefix);
        } else if p.is_file() && is_resource_file(&p) {
            if let Ok(rel) = p.strip_prefix(project_dir) {
                let rel_slash = rel.to_string_lossy().replace('\\', "/");
                let parent_prefix = p
                    .parent()
                    .and_then(|par| par.strip_prefix(project_dir).ok())
                    .map(|r| format!("/{}", r.to_string_lossy().replace('\\', "/")))
                    .unwrap_or_else(|| "/".to_string());
                by_prefix.entry(parent_prefix).or_default().push(rel_slash);
            }
        }
    }
}

pub fn is_resource_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "svg" | "webp" | "ico" | "bmp" | "gif"
    )
}

pub fn build_asset_items(
    project_dir: &Path,
    manifest: &ResourceManifest,
    collapsed_prefixes: &std::collections::HashSet<String>,
    filter: &str,
) -> Vec<AssetItem> {
    let q = filter.trim().to_ascii_lowercase();
    let mut items = Vec::new();
    for grp in &manifest.prefixes {
        let matching_files: Vec<&String> = grp
            .files
            .iter()
            .filter(|f| q.is_empty() || f.to_ascii_lowercase().contains(&q) || grp.prefix.to_ascii_lowercase().contains(&q))
            .collect();
        if !q.is_empty() && matching_files.is_empty() {
            continue;
        }
        let expanded = !collapsed_prefixes.contains(&grp.prefix);
        items.push(AssetItem {
            name: grp.prefix.clone().into(),
            relative_path: grp.prefix.clone().into(),
            kind: "prefix".into(),
            is_header: true,
            expanded,
            prefix: grp.prefix.clone().into(),
            thumbnail: Image::default(),
        });
        if expanded || !q.is_empty() {
            for rel in matching_files {
                let full_path = project_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                let file_name = Path::new(rel)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(rel.as_str());
                let kind = Path::new(rel)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("img")
                    .to_ascii_uppercase();
                let thumb = Image::load_from_path(&full_path).unwrap_or_default();
                items.push(AssetItem {
                    name: file_name.into(),
                    relative_path: rel.as_str().into(),
                    kind: kind.into(),
                    is_header: false,
                    expanded: false,
                    prefix: grp.prefix.clone().into(),
                    thumbnail: thumb,
                });
            }
        }
    }
    items
}

pub fn sync_resource_browser(
    ui: &MainWindow,
    project_dir: &Path,
    manifest: &ResourceManifest,
    collapsed_prefixes: &std::collections::HashSet<String>,
    filter: &str,
) {
    let items = build_asset_items(project_dir, manifest, collapsed_prefixes, filter);
    ui.set_asset_items(ModelRc::new(VecModel::from(items)));
}

pub fn pick_resource_files_dialog(initial: &Path) -> Vec<PathBuf> {
    let init_str = initial.to_string_lossy().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.InitialDirectory = '{init_str}'; \
         $d.Multiselect = $true; \
         $d.Filter = 'Images & Icons (*.png;*.svg;*.jpg;*.jpeg;*.ico;*.webp)|*.png;*.svg;*.jpg;*.jpeg;*.ico;*.webp|All files (*.*)|*.*'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $d.FileNames }}"
    );
    let Ok(out) = std::process::Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect()
}
