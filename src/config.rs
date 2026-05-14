use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DomainMode {
    SameSite,
    Any,
    AllowList,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MergeMode {
    Auto,
    Horizontal,
    Grid,
    Canvas,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestConfig {
    pub user_agent: Option<String>,
    pub referer: Option<String>,
    pub cookie: Option<String>,
    pub timeout_secs: u64,
    pub retries: usize,
    pub proxy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub output: PathBuf,
    pub classify: bool,
    pub dedupe: bool,
    pub naming: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub start_url: String,
    pub depth: usize,
    pub concurrency: usize,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub min_bytes: u64,
    pub max_bytes: Option<u64>,
    pub formats: Vec<String>,
    pub landscape: bool,
    pub include_keywords: Vec<String>,
    pub exclude_keywords: Vec<String>,
    pub domain_mode: DomainMode,
    pub allow_domains: Vec<String>,
    pub block_domains: Vec<String>,
    pub request: RequestConfig,
    pub storage: StorageConfig,
    pub report: Option<PathBuf>,
}
