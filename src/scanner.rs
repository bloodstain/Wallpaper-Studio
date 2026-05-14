use anyhow::{Context, Result};
use scraper::{Html, Selector};
use std::collections::{HashSet, VecDeque};
use url::Url;

use crate::config::{DomainMode, ScanConfig};
use crate::downloader;
use crate::filter;
use crate::report::{write_report, ScanSummary};
use crate::storage::Storage;

pub async fn scan(config: ScanConfig) -> Result<ScanSummary> {
    let client = downloader::build_client(&config.request)?;
    let base = Url::parse(&config.start_url).context("invalid start URL")?;
    let mut queue = VecDeque::from([(base.clone(), 0usize)]);
    let mut visited = HashSet::new();
    let mut image_urls = Vec::new();
    let mut pages_scanned = 0usize;

    if is_probable_image_url(&base) {
        image_urls.push(base.to_string());
        queue.clear();
    }

    while let Some((page_url, level)) = queue.pop_front() {
        if !visited.insert(page_url.to_string())
            || level > config.depth
            || !domain_allowed(&base, &page_url, &config)
        {
            continue;
        }
        let html = match downloader::fetch_text(&client, &page_url, &config.request).await {
            Ok(html) => html,
            Err(err) => {
                eprintln!("skip page {}: {err}", page_url);
                continue;
            }
        };
        pages_scanned += 1;
        let document = Html::parse_document(&html);
        gather_image_urls(&document, &page_url, &mut image_urls);
        if level < config.depth {
            gather_page_links(&document, &page_url, &base, &config, level + 1, &mut queue);
        }
    }

    image_urls.sort();
    image_urls.dedup();
    let candidates_found = image_urls.len();
    let storage = Storage::new(
        config.storage.clone(),
        base.domain().unwrap_or("site").to_string(),
    )
    .await?;
    let mut saved_images = Vec::new();
    let mut skipped = 0usize;

    for chunk in image_urls.chunks(config.concurrency) {
        let jobs = chunk.iter().map(|image_url| {
            let client = client.clone();
            let req = config.request.clone();
            let url = image_url.clone();
            async move {
                downloader::fetch_bytes(&client, &url, &req)
                    .await
                    .map(|bytes| (url, bytes))
            }
        });
        for result in futures::future::join_all(jobs).await {
            match result {
                Ok((url, bytes)) => match filter::inspect(&url, &bytes, &config) {
                    Ok(meta) if meta.accepted => match storage.save(&url, &bytes, &meta).await {
                        Ok(Some(saved)) => saved_images.push(saved),
                        Ok(None) => skipped += 1,
                        Err(err) => {
                            eprintln!("save failed {url}: {err}");
                            skipped += 1;
                        }
                    },
                    Ok(_) => skipped += 1,
                    Err(err) => {
                        eprintln!("filter failed {url}: {err}");
                        skipped += 1;
                    }
                },
                Err(err) => {
                    eprintln!("download failed: {err}");
                    skipped += 1;
                }
            }
        }
    }

    let saved = saved_images.len();
    let summary = ScanSummary {
        pages_scanned,
        candidates_found,
        saved,
        skipped,
        images: saved_images,
    };
    if let Some(path) = &config.report {
        write_report(path, &config, &summary)?;
    }
    Ok(summary)
}

fn gather_image_urls(document: &Html, page_url: &Url, out: &mut Vec<String>) {
    let img_selector = Selector::parse("img").unwrap();
    for node in document.select(&img_selector) {
        for attr in [
            "src",
            "data-src",
            "data-original",
            "data-lazy",
            "data-full",
            "srcset",
        ] {
            if let Some(value) = node.value().attr(attr) {
                push_image_urls(value, page_url, out);
            }
        }
    }
    let source_selector = Selector::parse("source").unwrap();
    for node in document.select(&source_selector) {
        for attr in ["src", "srcset"] {
            if let Some(value) = node.value().attr(attr) {
                push_image_urls(value, page_url, out);
            }
        }
    }
    let anchor_selector = Selector::parse("a").unwrap();
    for node in document.select(&anchor_selector) {
        if let Some(value) = node.value().attr("href") {
            push_image_urls(value, page_url, out);
        }
    }
}

fn push_image_urls(value: &str, page_url: &Url, out: &mut Vec<String>) {
    for part in value.split(',') {
        let token = part.trim().split_whitespace().next().unwrap_or("");
        if token.is_empty() {
            continue;
        }
        if let Ok(url) = page_url.join(token) {
            if is_probable_image_url(&url) {
                out.push(url.to_string());
            }
        }
    }
}

fn is_probable_image_url(url: &Url) -> bool {
    let path = url.path().to_lowercase();
    if [".jpg", ".jpeg", ".png", ".webp", ".avif", ".gif"]
        .iter()
        .any(|ext| path.ends_with(ext))
    {
        return true;
    }
    [
        "image",
        "img",
        "photo",
        "picture",
        "wallpaper",
        "getcroppingimg",
        "getoriginalimg",
        "file",
    ]
    .iter()
    .any(|marker| path.contains(marker))
}

fn gather_page_links(
    document: &Html,
    page_url: &Url,
    base: &Url,
    config: &ScanConfig,
    level: usize,
    queue: &mut VecDeque<(Url, usize)>,
) {
    let selector = Selector::parse("a").unwrap();
    for node in document.select(&selector) {
        if let Some(href) = node.value().attr("href") {
            if let Ok(url) = page_url.join(href) {
                if url.scheme().starts_with("http") && domain_allowed(base, &url, config) {
                    queue.push_back((url, level));
                }
            }
        }
    }
}

fn domain_allowed(base: &Url, url: &Url, config: &ScanConfig) -> bool {
    let domain = url.domain().unwrap_or("").to_lowercase();
    if config
        .block_domains
        .iter()
        .any(|d| domain.ends_with(&d.to_lowercase()))
    {
        return false;
    }
    match config.domain_mode {
        DomainMode::Any => true,
        DomainMode::SameSite => {
            base.domain().map(|d| domain.ends_with(d)).unwrap_or(false)
                || config
                    .allow_domains
                    .iter()
                    .any(|d| domain.ends_with(&d.to_lowercase()))
        }
        DomainMode::AllowList => config
            .allow_domains
            .iter()
            .any(|d| domain.ends_with(&d.to_lowercase())),
    }
}
