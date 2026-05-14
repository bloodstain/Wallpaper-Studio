use anyhow::Result;

mod app;
mod cli;
mod config;
mod scanner;
mod desktop;
mod downloader;
mod filter;
mod image_processor;
mod report;
mod storage;

#[tokio::main]
async fn main() -> Result<()> {
    cli::run().await
}
