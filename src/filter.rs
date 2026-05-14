use anyhow::Result;
use image::{imageops, ImageFormat, ImageReader};
use std::io::Cursor;

use crate::config::ScanConfig;

#[derive(Debug, Clone)]
pub struct ImageMeta {
    pub accepted: bool,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub bytes: u64,
    pub perceptual_hash: u64,
}

pub fn inspect(url: &str, bytes: &[u8], config: &ScanConfig) -> Result<ImageMeta> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let guessed_format = reader.format();
    let format = guessed_format
        .map(format_name)
        .or_else(|| extension(url))
        .unwrap_or_else(|| "unknown".into());
    let mut accepted = config
        .formats
        .iter()
        .any(|f| f.eq_ignore_ascii_case(&format));
    let byte_len = bytes.len() as u64;
    accepted &= byte_len >= config.min_bytes;
    if let Some(max) = config.max_bytes {
        accepted &= byte_len <= max;
    }
    accepted &= keyword_match(url, &config.include_keywords, &config.exclude_keywords);

    let image = reader.decode()?;
    let width = image.width();
    let height = image.height();
    let perceptual_hash = average_hash(&image);
    accepted &= width >= config.min_width && height >= config.min_height;
    if let Some(max_width) = config.max_width {
        accepted &= width <= max_width;
    }
    if let Some(max_height) = config.max_height {
        accepted &= height <= max_height;
    }
    if config.landscape {
        accepted &= width >= height;
    }

    Ok(ImageMeta {
        accepted,
        width,
        height,
        format,
        bytes: byte_len,
        perceptual_hash,
    })
}

fn format_name(format: ImageFormat) -> String {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Avif => "avif",
        ImageFormat::Gif => "gif",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        _ => "unknown",
    }
    .to_string()
}

fn extension(url: &str) -> Option<String> {
    let path = url.split('?').next().unwrap_or(url);
    path.rsplit('.')
        .next()
        .map(|s| s.to_ascii_lowercase())
        .filter(|s| s.len() <= 5)
}

fn keyword_match(url: &str, includes: &[String], excludes: &[String]) -> bool {
    let lower = url.to_lowercase();
    if excludes.iter().any(|k| lower.contains(&k.to_lowercase())) {
        return false;
    }
    includes.is_empty() || includes.iter().any(|k| lower.contains(&k.to_lowercase()))
}

fn average_hash(image: &image::DynamicImage) -> u64 {
    let gray = image
        .resize_exact(8, 8, imageops::FilterType::Triangle)
        .to_luma8();
    let pixels: Vec<u8> = gray.pixels().map(|p| p[0]).collect();
    let avg = pixels.iter().map(|v| *v as u32).sum::<u32>() / pixels.len() as u32;
    pixels.iter().enumerate().fold(0u64, |acc, (idx, value)| {
        if *value as u32 >= avg {
            acc | (1u64 << idx)
        } else {
            acc
        }
    })
}
