use anyhow::Result;
use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tokio::fs;
use url::Url;

use crate::config::StorageConfig;
use crate::filter::ImageMeta;
use crate::report::SavedImage;

pub struct Storage {
    config: StorageConfig,
    site: String,
    index_path: PathBuf,
}

impl Storage {
    pub async fn new(config: StorageConfig, site: String) -> Result<Self> {
        fs::create_dir_all(&config.output).await?;
        let index_path = config.output.join(".wallpaper_hashes.json");
        Ok(Self {
            config,
            site: sanitize(&site),
            index_path,
        })
    }

    pub async fn save(
        &self,
        url: &str,
        bytes: &[u8],
        meta: &ImageMeta,
    ) -> Result<Option<SavedImage>> {
        let hash = hex::encode(Sha256::digest(bytes));
        if self.config.dedupe && self.hash_seen(&hash, meta.perceptual_hash).await? {
            return Ok(None);
        }

        let dir = self.target_dir(meta);
        fs::create_dir_all(&dir).await?;
        let timestamp = Local::now().format("%Y%m%d%H%M%S").to_string();
        let stem = self
            .config
            .naming
            .replace("{site}", &self.site)
            .replace("{width}", &meta.width.to_string())
            .replace("{height}", &meta.height.to_string())
            .replace("{timestamp}", &timestamp)
            .replace("{hash}", &hash[..12]);
        let mut path = dir.join(format!("{}.{}", sanitize(&stem), meta.format));
        let mut counter = 1;
        while fs::try_exists(&path).await? {
            path = dir.join(format!("{}_{}.{}", sanitize(&stem), counter, meta.format));
            counter += 1;
        }

        fs::write(&path, bytes).await?;
        if self.config.dedupe {
            self.append_hash(&hash, meta.perceptual_hash).await?;
        }
        Ok(Some(SavedImage {
            url: url.to_string(),
            path,
            width: meta.width,
            height: meta.height,
            bytes: meta.bytes,
            hash,
        }))
    }

    fn target_dir(&self, meta: &ImageMeta) -> PathBuf {
        if !self.config.classify {
            return self.config.output.clone();
        }
        let now = Local::now();
        self.config
            .output
            .join(&self.site)
            .join(format!("{}x{}", meta.width, meta.height))
            .join(format!(
                "{:04}-{:02}-{:02}",
                now.year(),
                now.month(),
                now.day()
            ))
            .join(&meta.format)
    }

    async fn hash_seen(&self, hash: &str, perceptual_hash: u64) -> Result<bool> {
        if !fs::try_exists(&self.index_path).await? {
            return Ok(false);
        }
        let text = fs::read_to_string(&self.index_path)
            .await
            .unwrap_or_default();
        let hashes: Vec<HashEntry> = serde_json::from_str(&text).unwrap_or_default();
        Ok(hashes
            .iter()
            .any(|h| h.sha256 == hash || h.perceptual_hash == perceptual_hash))
    }

    async fn append_hash(&self, hash: &str, perceptual_hash: u64) -> Result<()> {
        let mut hashes = if fs::try_exists(&self.index_path).await? {
            serde_json::from_str::<Vec<HashEntry>>(
                &fs::read_to_string(&self.index_path)
                    .await
                    .unwrap_or_default(),
            )
            .unwrap_or_default()
        } else {
            Vec::new()
        };
        hashes.push(HashEntry {
            sha256: hash.to_string(),
            perceptual_hash,
        });
        fs::write(&self.index_path, serde_json::to_string_pretty(&hashes)?).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HashEntry {
    sha256: String,
    perceptual_hash: u64,
}

fn sanitize(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[allow(dead_code)]
fn site_from_url(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|u| u.domain().map(str::to_string))
        .unwrap_or_else(|| "site".into())
}
