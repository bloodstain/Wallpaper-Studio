use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use crate::config::{DomainMode, MergeMode, RequestConfig, ScanConfig, StorageConfig};
use crate::{app, image_processor, scanner};

#[derive(Parser, Debug)]
#[command(name = "wallpaper_studio")]
#[command(about = "Pure Rust wallpaper studio, GUI, and image processing tool")]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Gui,
    Scan {
        url: String,
        #[arg(short, long, default_value = "wallpapers")]
        output: PathBuf,
        #[arg(long, default_value_t = 1920)]
        min_width: u32,
        #[arg(long, default_value_t = 1080)]
        min_height: u32,
        #[arg(long)]
        max_width: Option<u32>,
        #[arg(long)]
        max_height: Option<u32>,
        #[arg(long, default_value_t = 0)]
        min_bytes: u64,
        #[arg(long)]
        max_bytes: Option<u64>,
        #[arg(long, default_value_t = 0)]
        depth: usize,
        #[arg(long, default_value_t = 8)]
        concurrency: usize,
        #[arg(long, default_value_t = 20)]
        timeout_secs: u64,
        #[arg(long, default_value_t = 2)]
        retries: usize,
        #[arg(long, value_enum, default_value_t = DomainArg::SameSite)]
        domain_mode: DomainArg,
        #[arg(long, value_delimiter = ',')]
        allow_domain: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        block_domain: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        include_keyword: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        exclude_keyword: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        format: Vec<String>,
        #[arg(long, default_value_t = true, action = ArgAction::Set)]
        landscape: bool,
        #[arg(long, default_value_t = true)]
        classify: bool,
        #[arg(long, default_value_t = true)]
        dedupe: bool,
        #[arg(long, default_value = "{site}_{width}x{height}_{timestamp}_{hash}")]
        naming: String,
        #[arg(long)]
        user_agent: Option<String>,
        #[arg(long)]
        referer: Option<String>,
        #[arg(long)]
        cookie: Option<String>,
        #[arg(long)]
        proxy: Option<String>,
        #[arg(long)]
        report: Option<PathBuf>,
    },
    Merge {
        images: Vec<PathBuf>,
        #[arg(short, long, default_value = "merged.jpg")]
        output: PathBuf,
        #[arg(long, value_enum, default_value_t = MergeArg::Auto)]
        mode: MergeArg,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long, default_value = "#111111")]
        background: String,
        #[arg(long, default_value_t = false)]
        blur_background: bool,
        #[arg(long)]
        watermark: Option<String>,
        #[arg(long)]
        logo: Option<PathBuf>,
    },
    Watermark {
        image: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(short, long)]
        text: String,
        #[arg(long, default_value_t = 0.65)]
        opacity: f32,
        #[arg(long, default_value_t = 42)]
        font_size: u32,
        #[arg(long, default_value = "#666666")]
        color: String,
        #[arg(long, default_value_t = 260)]
        spacing_x: u32,
        #[arg(long, default_value_t = 180)]
        spacing_y: u32,
        #[arg(long, default_value_t = -28.0)]
        angle: f32,
    },
}

#[derive(Clone, Debug, ValueEnum)]
enum DomainArg {
    SameSite,
    Any,
    AllowList,
}

#[derive(Clone, Debug, ValueEnum)]
enum MergeArg {
    Auto,
    Horizontal,
    Grid,
    Canvas,
}

pub async fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None | Some(Commands::Gui) => app::run_gui(),
        Some(Commands::Scan {
            url,
            output,
            min_width,
            min_height,
            max_width,
            max_height,
            min_bytes,
            max_bytes,
            depth,
            concurrency,
            timeout_secs,
            retries,
            domain_mode,
            allow_domain,
            block_domain,
            include_keyword,
            exclude_keyword,
            format,
            landscape,
            classify,
            dedupe,
            naming,
            user_agent,
            referer,
            cookie,
            proxy,
            report,
        }) => {
            let config = build_scan_config(
                url,
                output,
                min_width,
                min_height,
                max_width,
                max_height,
                min_bytes,
                max_bytes,
                depth,
                concurrency,
                timeout_secs,
                retries,
                domain_mode,
                allow_domain,
                block_domain,
                include_keyword,
                exclude_keyword,
                format,
                landscape,
                classify,
                dedupe,
                naming,
                user_agent,
                referer,
                cookie,
                proxy,
                report,
            );
            let summary = scanner::scan(config).await?;
            println!(
                "Scan complete: {} pages, {} candidates, {} saved, {} skipped",
                summary.pages_scanned, summary.candidates_found, summary.saved, summary.skipped
            );
            Ok(())
        }
        Some(Commands::Merge {
            images,
            output,
            mode,
            width,
            height,
            background,
            blur_background,
            watermark,
            logo,
        }) => {
            let mode = match mode {
                MergeArg::Auto => MergeMode::Auto,
                MergeArg::Horizontal => MergeMode::Horizontal,
                MergeArg::Grid => MergeMode::Grid,
                MergeArg::Canvas => MergeMode::Canvas,
            };
            image_processor::merge(
                images,
                output.clone(),
                mode,
                width,
                height,
                background,
                blur_background,
                watermark,
                logo,
            )?;
            println!("Image written to {}", output.display());
            Ok(())
        }
        Some(Commands::Watermark {
            image,
            output,
            text,
            opacity,
            font_size,
            color,
            spacing_x,
            spacing_y,
            angle,
        }) => {
            image_processor::watermark_image(
                image,
                output.clone(),
                text,
                opacity,
                spacing_x,
                spacing_y,
                angle,
                font_size,
                color,
            )?;
            println!("Image written to {}", output.display());
            Ok(())
        }
    }
}

fn build_scan_config(
    url: String,
    output: PathBuf,
    min_width: u32,
    min_height: u32,
    max_width: Option<u32>,
    max_height: Option<u32>,
    min_bytes: u64,
    max_bytes: Option<u64>,
    depth: usize,
    concurrency: usize,
    timeout_secs: u64,
    retries: usize,
    domain_mode: DomainArg,
    allow_domain: Vec<String>,
    block_domain: Vec<String>,
    include_keyword: Vec<String>,
    exclude_keyword: Vec<String>,
    format: Vec<String>,
    landscape: bool,
    classify: bool,
    dedupe: bool,
    naming: String,
    user_agent: Option<String>,
    referer: Option<String>,
    cookie: Option<String>,
    proxy: Option<String>,
    report: Option<PathBuf>,
) -> ScanConfig {
    let formats = if format.is_empty() {
        vec![
            "jpg".into(),
            "jpeg".into(),
            "png".into(),
            "webp".into(),
            "avif".into(),
            "gif".into(),
        ]
    } else {
        format
    };
    ScanConfig {
        start_url: url,
        depth,
        concurrency: concurrency.max(1),
        min_width,
        min_height,
        max_width,
        max_height,
        min_bytes,
        max_bytes,
        formats,
        landscape,
        include_keywords: include_keyword,
        exclude_keywords: exclude_keyword,
        domain_mode: match domain_mode {
            DomainArg::SameSite => DomainMode::SameSite,
            DomainArg::Any => DomainMode::Any,
            DomainArg::AllowList => DomainMode::AllowList,
        },
        allow_domains: allow_domain,
        block_domains: block_domain,
        request: RequestConfig {
            user_agent,
            referer,
            cookie,
            timeout_secs,
            retries,
            proxy,
        },
        storage: StorageConfig {
            output,
            classify,
            dedupe,
            naming,
        },
        report,
    }
}
