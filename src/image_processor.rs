use ab_glyph::{FontArc, PxScale};
use anyhow::{anyhow, Context, Result};
use image::{
    codecs::jpeg::JpegEncoder, imageops, DynamicImage, GenericImageView, ImageFormat, Rgba,
    RgbaImage,
};
use imageproc::drawing::draw_text_mut;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use crate::config::MergeMode;

pub fn merge(
    images: Vec<PathBuf>,
    output: PathBuf,
    mode: MergeMode,
    width: Option<u32>,
    height: Option<u32>,
    background: String,
    blur_background: bool,
    watermark: Option<String>,
    logo: Option<PathBuf>,
) -> Result<()> {
    if images.is_empty() {
        return Err(anyhow!("at least one image is required"));
    }
    let loaded = images
        .iter()
        .map(|p| image::open(p).with_context(|| format!("failed to open {}", p.display())))
        .collect::<Result<Vec<_>>>()?;
    let mut canvas = match mode {
        MergeMode::Auto => auto_layout(
            &loaded,
            width.unwrap_or(3840),
            height.unwrap_or(2160),
            parse_color(&background),
        ),
        MergeMode::Horizontal => horizontal(&loaded),
        MergeMode::Grid => grid(&loaded),
        MergeMode::Canvas => canvas(
            &loaded,
            width.unwrap_or(3840),
            height.unwrap_or(2160),
            parse_color(&background),
            blur_background,
        ),
    };
    if let Some(text) = watermark {
        add_text_watermark(&mut canvas, &text);
    }
    if let Some(logo_path) = logo {
        add_logo(&mut canvas, &logo_path)?;
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    canvas.save(&output)?;
    Ok(())
}

pub fn watermark_image(
    input: PathBuf,
    output: PathBuf,
    text: String,
    opacity: f32,
    spacing_x: u32,
    spacing_y: u32,
    angle: f32,
    font_size: u32,
    color: String,
) -> Result<()> {
    if text.trim().is_empty() {
        return Err(anyhow!("watermark text is required"));
    }
    let mut image =
        image::open(&input).with_context(|| format!("failed to open {}", input.display()))?;
    add_tiled_watermark(
        &mut image,
        &text,
        opacity.clamp(0.0, 1.0),
        spacing_x.max(40),
        spacing_y.max(40),
        angle,
        font_size.max(8),
        parse_rgb(&color),
    );
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    save_high_quality(&image, &output)
}

fn auto_layout(
    images: &[DynamicImage],
    target_width: u32,
    target_height: u32,
    bg: Rgba<u8>,
) -> DynamicImage {
    if images.len() == 1 {
        return canvas(images, target_width, target_height, bg, true);
    }

    let layouts = candidate_layouts(images.len());
    let target_ratio = target_width as f32 / target_height as f32;
    let best = layouts
        .into_iter()
        .min_by(|a, b| {
            let sa = layout_score(images, *a, target_ratio);
            let sb = layout_score(images, *b, target_ratio);
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or((images.len() as u32, 1));

    layout_grid(images, best.0, best.1, target_width, target_height, bg)
}

fn candidate_layouts(count: usize) -> Vec<(u32, u32)> {
    let count = count as u32;
    let mut layouts = Vec::new();
    for rows in 1..=count {
        let cols = (count + rows - 1) / rows;
        layouts.push((cols, rows));
        layouts.push((rows, cols));
    }
    layouts.sort();
    layouts.dedup();
    layouts
}

fn layout_score(images: &[DynamicImage], (cols, rows): (u32, u32), target_ratio: f32) -> f32 {
    let layout_ratio = cols as f32 / rows as f32;
    let ratio_penalty = (layout_ratio - target_ratio).abs() * 1.8;
    let capacity_penalty = (cols * rows).saturating_sub(images.len() as u32) as f32 * 0.35;
    let mut crop_penalty = 0.0;
    let cell_ratio = target_ratio * rows as f32 / cols as f32;
    for img in images {
        let img_ratio = img.width() as f32 / img.height() as f32;
        crop_penalty += (img_ratio.ln() - cell_ratio.ln()).abs();
    }
    ratio_penalty + capacity_penalty + crop_penalty / images.len() as f32
}

fn layout_grid(
    images: &[DynamicImage],
    cols: u32,
    rows: u32,
    width: u32,
    height: u32,
    bg: Rgba<u8>,
) -> DynamicImage {
    let gap = if images.len() <= 2 { 0 } else { 10 };
    let total_gap_x = gap * cols.saturating_sub(1);
    let total_gap_y = gap * rows.saturating_sub(1);
    let cell_w = ((width - total_gap_x) / cols).max(1);
    let cell_h = ((height - total_gap_y) / rows).max(1);
    let mut out = RgbaImage::from_pixel(width, height, bg);

    for (idx, img) in images.iter().enumerate() {
        let idx = idx as u32;
        let x = (idx % cols) * (cell_w + gap);
        let y = (idx / cols) * (cell_h + gap);
        let tile = smart_fit(img, cell_w, cell_h);
        imageops::overlay(&mut out, &tile.to_rgba8(), x.into(), y.into());
    }

    DynamicImage::ImageRgba8(out)
}

fn smart_fit(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    let img_ratio = img.width() as f32 / img.height() as f32;
    let cell_ratio = width as f32 / height as f32;
    if (img_ratio.ln() - cell_ratio.ln()).abs() > 0.55 {
        contain_on_blur(img, width, height)
    } else {
        cover(img, width, height)
    }
}

fn contain_on_blur(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    let mut out = img
        .resize_exact(width, height, imageops::FilterType::Gaussian)
        .blur(14.0)
        .to_rgba8();
    let fitted = contain(img, width, height);
    let x = (width.saturating_sub(fitted.width())) / 2;
    let y = (height.saturating_sub(fitted.height())) / 2;
    imageops::overlay(&mut out, &fitted.to_rgba8(), x.into(), y.into());
    DynamicImage::ImageRgba8(out)
}

fn horizontal(images: &[DynamicImage]) -> DynamicImage {
    let height = images.iter().map(|i| i.height()).max().unwrap_or(1);
    let widths: Vec<u32> = images.iter().map(|i| scaled_width(i, height)).collect();
    let width: u32 = widths.iter().sum();
    let mut out = RgbaImage::from_pixel(width, height, Rgba([17, 17, 17, 255]));
    let mut x = 0;
    for (img, w) in images.iter().zip(widths) {
        let resized = img
            .resize_exact(w, height, imageops::FilterType::Lanczos3)
            .to_rgba8();
        imageops::overlay(&mut out, &resized, x.into(), 0);
        x += w;
    }
    DynamicImage::ImageRgba8(out)
}

fn grid(images: &[DynamicImage]) -> DynamicImage {
    let cols = 3u32;
    let rows = ((images.len() as f32) / cols as f32).ceil() as u32;
    let cell_w = 640u32;
    let cell_h = 360u32;
    let mut out =
        RgbaImage::from_pixel(cols * cell_w, rows.max(1) * cell_h, Rgba([17, 17, 17, 255]));
    for (idx, img) in images.iter().enumerate() {
        let x = (idx as u32 % cols) * cell_w;
        let y = (idx as u32 / cols) * cell_h;
        let tile = cover(img, cell_w, cell_h);
        imageops::overlay(&mut out, &tile.to_rgba8(), x.into(), y.into());
    }
    DynamicImage::ImageRgba8(out)
}

fn canvas(
    images: &[DynamicImage],
    width: u32,
    height: u32,
    bg: Rgba<u8>,
    blur_background: bool,
) -> DynamicImage {
    let first = &images[0];
    let mut out = if blur_background {
        first
            .resize_exact(width, height, imageops::FilterType::Gaussian)
            .blur(18.0)
            .to_rgba8()
    } else {
        RgbaImage::from_pixel(width, height, bg)
    };
    let fitted = contain(first, width, height);
    let x = (width.saturating_sub(fitted.width())) / 2;
    let y = (height.saturating_sub(fitted.height())) / 2;
    imageops::overlay(&mut out, &fitted.to_rgba8(), x.into(), y.into());
    DynamicImage::ImageRgba8(out)
}

fn cover(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    let scale = (width as f32 / img.width() as f32).max(height as f32 / img.height() as f32);
    let w = (img.width() as f32 * scale).round() as u32;
    let h = (img.height() as f32 * scale).round() as u32;
    let resized = img.resize_exact(w, h, imageops::FilterType::Lanczos3);
    let x = (w - width) / 2;
    let y = (h - height) / 2;
    resized.crop_imm(x, y, width, height)
}

fn contain(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    let scale = (width as f32 / img.width() as f32).min(height as f32 / img.height() as f32);
    let w = (img.width() as f32 * scale).round().max(1.0) as u32;
    let h = (img.height() as f32 * scale).round().max(1.0) as u32;
    img.resize_exact(w, h, imageops::FilterType::Lanczos3)
}

fn scaled_width(img: &DynamicImage, target_height: u32) -> u32 {
    ((img.width() as f32 * target_height as f32 / img.height() as f32).round() as u32).max(1)
}

fn parse_color(value: &str) -> Rgba<u8> {
    let hex = value.trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(v) = u32::from_str_radix(hex, 16) {
            return Rgba([
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
                255,
            ]);
        }
    }
    Rgba([17, 17, 17, 255])
}

fn parse_rgb(value: &str) -> [u8; 3] {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(v) = u32::from_str_radix(hex, 16) {
            return [
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
            ];
        }
    }
    [96, 96, 96]
}

fn add_text_watermark(img: &mut DynamicImage, text: &str) {
    add_text_watermark_with_opacity(img, text, 0.70);
}

fn add_tiled_watermark(
    img: &mut DynamicImage,
    text: &str,
    opacity: f32,
    spacing_x: u32,
    spacing_y: u32,
    angle: f32,
    font_size: u32,
    color: [u8; 3],
) {
    let (w, h) = img.dimensions();
    let mut base = img.to_rgba8();
    let Some(font) = load_system_font() else {
        *img = DynamicImage::ImageRgba8(base);
        return;
    };

    let scale = font_size as f32;
    let alpha = (opacity * 255.0).clamp(0.0, 255.0) as u8;
    let text_w = (text.chars().count() as f32 * scale * 0.9).ceil() as u32 + 40;
    let text_h = (scale * 1.8).ceil() as u32 + 30;
    let tile_w = text_w.max(spacing_x);
    let tile_h = text_h.max(spacing_y);
    let diagonal = (((tile_w * tile_w + tile_h * tile_h) as f32).sqrt().ceil() as u32).max(1);

    let mut text_layer = RgbaImage::from_pixel(diagonal, diagonal, Rgba([0, 0, 0, 0]));
    let tx = ((diagonal.saturating_sub(text_w)) / 2) as i32;
    let ty = ((diagonal.saturating_sub(text_h)) / 2) as i32;
    draw_text_mut(
        &mut text_layer,
        Rgba([color[0], color[1], color[2], alpha]),
        tx,
        ty,
        PxScale::from(scale),
        &font,
        text,
    );

    let rotated = rotate_layer(&text_layer, angle);
    let start_x = -(rotated.width() as i32);
    let start_y = -(rotated.height() as i32);
    let step_x = spacing_x.max(rotated.width() / 2).max(40) as i32;
    let step_y = spacing_y.max(rotated.height() / 2).max(40) as i32;
    let end_x = w as i32 + rotated.width() as i32;
    let end_y = h as i32 + rotated.height() as i32;

    let mut y = start_y;
    let mut row = 0;
    while y < end_y {
        let offset = if row % 2 == 0 { 0 } else { step_x / 2 };
        let mut x = start_x + offset;
        while x < end_x {
            overlay_alpha(&mut base, &rotated, x, y);
            x += step_x;
        }
        y += step_y;
        row += 1;
    }

    *img = DynamicImage::ImageRgba8(base);
}

fn add_text_watermark_with_opacity(img: &mut DynamicImage, text: &str, opacity: f32) {
    let (w, h) = img.dimensions();
    let mut rgba = img.to_rgba8();
    let scale = ((w.max(h) as f32) / 95.0).clamp(18.0, 46.0);
    let block_w = ((text.chars().count() as f32 * scale * 0.82) as u32 + 34)
        .clamp(120, w.saturating_sub(20).max(120));
    let block_h = (scale as u32 + 24).max(42);
    let x0 = w.saturating_sub(block_w + 20);
    let y0 = h.saturating_sub(block_h + 20);
    let bg_alpha = (opacity * 120.0).clamp(0.0, 160.0) / 255.0;
    for y in y0..(y0 + block_h).min(h) {
        for x in x0..(x0 + block_w).min(w) {
            let base = rgba.get_pixel(x, y);
            let inv = 1.0 - bg_alpha;
            let blended = Rgba([
                (base[0] as f32 * inv) as u8,
                (base[1] as f32 * inv) as u8,
                (base[2] as f32 * inv) as u8,
                255,
            ]);
            rgba.put_pixel(x, y, blended);
        }
    }
    if let Some(font) = load_system_font() {
        let alpha = (opacity * 255.0).clamp(0.0, 255.0) as u8;
        draw_text_mut(
            &mut rgba,
            Rgba([255, 255, 255, alpha]),
            x0 as i32 + 14,
            y0 as i32 + 10,
            PxScale::from(scale),
            &font,
            text,
        );
    }
    *img = DynamicImage::ImageRgba8(rgba);
}

fn save_high_quality(img: &DynamicImage, output: &PathBuf) -> Result<()> {
    let format = output
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase());
    match format.as_deref() {
        Some("jpg") | Some("jpeg") => {
            let file = File::create(output)?;
            let mut writer = BufWriter::new(file);
            let mut encoder = JpegEncoder::new_with_quality(&mut writer, 100);
            encoder.encode_image(img)?;
        }
        Some("png") => img.save_with_format(output, ImageFormat::Png)?,
        Some("webp") => img.save_with_format(output, ImageFormat::WebP)?,
        _ => img.save(output)?,
    }
    Ok(())
}

fn load_system_font() -> Option<FontArc> {
    let candidates = [
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "C:/Windows/Fonts/arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = FontArc::try_from_vec(bytes) {
                return Some(font);
            }
        }
    }
    None
}

fn rotate_layer(layer: &RgbaImage, angle_degrees: f32) -> RgbaImage {
    let radians = angle_degrees.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();
    let w = layer.width() as f32;
    let h = layer.height() as f32;
    let new_w = (w * cos.abs() + h * sin.abs()).ceil().max(1.0) as u32;
    let new_h = (w * sin.abs() + h * cos.abs()).ceil().max(1.0) as u32;
    let mut out = RgbaImage::from_pixel(new_w, new_h, Rgba([0, 0, 0, 0]));
    let cx = w / 2.0;
    let cy = h / 2.0;
    let ncx = new_w as f32 / 2.0;
    let ncy = new_h as f32 / 2.0;

    for y in 0..new_h {
        for x in 0..new_w {
            let dx = x as f32 - ncx;
            let dy = y as f32 - ncy;
            let src_x = dx * cos + dy * sin + cx;
            let src_y = -dx * sin + dy * cos + cy;
            if src_x >= 0.0 && src_y >= 0.0 && src_x < w && src_y < h {
                let pixel = layer.get_pixel(src_x as u32, src_y as u32);
                if pixel[3] > 0 {
                    out.put_pixel(x, y, *pixel);
                }
            }
        }
    }
    out
}

fn overlay_alpha(base: &mut RgbaImage, overlay: &RgbaImage, x0: i32, y0: i32) {
    for oy in 0..overlay.height() as i32 {
        let by = y0 + oy;
        if by < 0 || by >= base.height() as i32 {
            continue;
        }
        for ox in 0..overlay.width() as i32 {
            let bx = x0 + ox;
            if bx < 0 || bx >= base.width() as i32 {
                continue;
            }
            let top = overlay.get_pixel(ox as u32, oy as u32);
            let alpha = top[3] as f32 / 255.0;
            if alpha <= 0.0 {
                continue;
            }
            let bottom = base.get_pixel(bx as u32, by as u32);
            let inv = 1.0 - alpha;
            let blended = Rgba([
                (top[0] as f32 * alpha + bottom[0] as f32 * inv) as u8,
                (top[1] as f32 * alpha + bottom[1] as f32 * inv) as u8,
                (top[2] as f32 * alpha + bottom[2] as f32 * inv) as u8,
                bottom[3],
            ]);
            base.put_pixel(bx as u32, by as u32, blended);
        }
    }
}

fn add_logo(img: &mut DynamicImage, logo_path: &PathBuf) -> Result<()> {
    let logo = image::open(logo_path)?
        .resize(180, 180, imageops::FilterType::Lanczos3)
        .to_rgba8();
    let mut rgba = img.to_rgba8();
    let x = rgba.width().saturating_sub(logo.width() + 24);
    let y = 24;
    imageops::overlay(&mut rgba, &logo, x.into(), y.into());
    *img = DynamicImage::ImageRgba8(rgba);
    Ok(())
}
