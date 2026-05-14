use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::config::ScanConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedImage {
    pub url: String,
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub pages_scanned: usize,
    pub candidates_found: usize,
    pub saved: usize,
    pub skipped: usize,
    pub images: Vec<SavedImage>,
}

pub fn write_report(path: &Path, config: &ScanConfig, summary: &ScanSummary) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut markdown = String::new();
    markdown.push_str("# Wallpaper Studio Report\n\n");
    markdown.push_str("## Summary\n\n");
    markdown.push_str(&format!("- Start URL: `{}`\n", config.start_url));
    markdown.push_str(&format!("- Pages scanned: {}\n", summary.pages_scanned));
    markdown.push_str(&format!(
        "- Image candidates: {}\n",
        summary.candidates_found
    ));
    markdown.push_str(&format!("- Saved: {}\n", summary.saved));
    markdown.push_str(&format!("- Skipped: {}\n", summary.skipped));
    markdown.push_str(&format!(
        "- Min resolution: {}x{}\n",
        config.min_width, config.min_height
    ));
    markdown.push_str(&format!(
        "- Output: `{}`\n\n",
        config.storage.output.display()
    ));
    markdown.push_str("## Saved Images\n\n");
    if summary.images.is_empty() {
        markdown.push_str("No images were saved.\n");
    } else {
        for image in &summary.images {
            markdown.push_str(&format!(
                "- `{}` - {}x{}, {} bytes, source: {}\n",
                image.path.display(),
                image.width,
                image.height,
                image.bytes,
                image.url
            ));
        }
    }
    let json_path = path.with_extension("json");
    std::fs::write(path, markdown)?;
    std::fs::write(json_path, serde_json::to_string_pretty(summary)?)?;
    Ok(())
}
