use anyhow::{Context, Result};
use reqwest::{Client, Proxy, Url};
use std::time::Duration;

use crate::config::RequestConfig;

pub fn build_client(config: &RequestConfig) -> Result<Client> {
    let mut builder = Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs))
        .redirect(reqwest::redirect::Policy::limited(10));
    if let Some(proxy) = &config.proxy {
        builder = builder.proxy(Proxy::all(proxy).context("invalid proxy")?);
    }
    if let Some(ua) = &config.user_agent {
        builder = builder.user_agent(ua);
    } else {
        builder = builder.user_agent("wallpaper_studio/0.1 (+https://local)");
    }
    builder.build().context("failed to build HTTP client")
}

pub async fn fetch_text(client: &Client, url: &Url, config: &RequestConfig) -> Result<String> {
    let mut last_error = None;
    for _ in 0..=config.retries {
        let mut req = client.get(url.clone());
        if let Some(referer) = &config.referer {
            req = req.header("Referer", referer);
        }
        if let Some(cookie) = &config.cookie {
            req = req.header("Cookie", cookie);
        }
        match req.send().await.and_then(|r| r.error_for_status()) {
            Ok(resp) => return resp.text().await.context("failed to read response text"),
            Err(err) => last_error = Some(err),
        }
    }
    Err(last_error.unwrap().into())
}

pub async fn fetch_bytes(client: &Client, url: &str, config: &RequestConfig) -> Result<Vec<u8>> {
    let mut last_error = None;
    for _ in 0..=config.retries {
        let mut req = client.get(url);
        if let Some(referer) = &config.referer {
            req = req.header("Referer", referer);
        }
        if let Some(cookie) = &config.cookie {
            req = req.header("Cookie", cookie);
        }
        match req.send().await.and_then(|r| r.error_for_status()) {
            Ok(resp) => {
                return Ok(resp
                    .bytes()
                    .await
                    .context("failed to read image bytes")?
                    .to_vec())
            }
            Err(err) => last_error = Some(err),
        }
    }
    Err(last_error.unwrap().into())
}
