use anyhow::{anyhow, Result};
use eframe::egui;
use image::GenericImageView;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::config::{DomainMode, MergeMode, RequestConfig, ScanConfig, StorageConfig};
use crate::desktop;
use crate::image_processor;
use crate::report::ScanSummary;
use crate::scanner;

const BG: egui::Color32 = egui::Color32::from_rgb(244, 246, 248);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
const SURFACE_ALT: egui::Color32 = egui::Color32::from_rgb(249, 250, 252);
const BORDER: egui::Color32 = egui::Color32::from_rgb(219, 224, 232);
const TEXT: egui::Color32 = egui::Color32::from_rgb(31, 36, 45);
const MUTED: egui::Color32 = egui::Color32::from_rgb(105, 113, 128);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(25, 132, 126);
const ACCENT_DARK: egui::Color32 = egui::Color32::from_rgb(17, 102, 98);
const WARM: egui::Color32 = egui::Color32::from_rgb(205, 112, 63);

pub fn run_gui() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([980.0, 660.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Wallpaper Studio",
        options,
        Box::new(|creation_context| {
            configure_chinese_fonts(&creation_context.egui_ctx);
            configure_style(&creation_context.egui_ctx);
            Ok(Box::<WallpaperApp>::default())
        }),
    )
    .map_err(|err| anyhow!(err.to_string()))
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(13.0, 7.0);
    style.spacing.interact_size = egui::vec2(40.0, 32.0);
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = egui::Color32::from_rgb(232, 236, 242);
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.widgets.noninteractive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(249, 251, 253);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(239, 247, 246);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(226, 241, 239);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_DARK);
    style.visuals.window_shadow = egui::epaint::Shadow::NONE;
    ctx.set_style(style);
}

fn configure_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/simsun.ttc",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".into(), egui::FontData::from_owned(bytes));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, "cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
    ctx.set_fonts(fonts);
}

#[derive(Default)]
struct WallpaperApp {
    tab: Tab,
    scan: ScanForm,
    merge: MergeForm,
    watermark: WatermarkForm,
    library: LibraryState,
    preview: PreviewCache,
    task: Option<Receiver<TaskMessage>>,
    busy: bool,
    status: String,
    merge_result: String,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Scan,
    Library,
    Merge,
    Watermark,
}

struct ScanForm {
    url: String,
    output: String,
    min_width: u32,
    min_height: u32,
    max_width: String,
    max_height: String,
    min_mb: f32,
    max_mb: String,
    depth: usize,
    concurrency: usize,
    timeout_secs: u64,
    retries: usize,
    domain_mode: DomainMode,
    allow_domains: String,
    block_domains: String,
    include_keywords: String,
    exclude_keywords: String,
    formats: String,
    landscape: bool,
    classify: bool,
    dedupe: bool,
    user_agent: String,
    referer: String,
    cookie: String,
    proxy: String,
    report: String,
}

impl Default for ScanForm {
    fn default() -> Self {
        Self {
            url: String::new(),
            output: "wallpapers".into(),
            min_width: 1920,
            min_height: 1080,
            max_width: String::new(),
            max_height: String::new(),
            min_mb: 0.0,
            max_mb: String::new(),
            depth: 0,
            concurrency: 8,
            timeout_secs: 20,
            retries: 2,
            domain_mode: DomainMode::SameSite,
            allow_domains: String::new(),
            block_domains: String::new(),
            include_keywords: String::new(),
            exclude_keywords: "avatar,icon,thumbnail,logo".into(),
            formats: "jpg,jpeg,png,webp,avif,gif".into(),
            landscape: true,
            classify: true,
            dedupe: true,
            user_agent: String::new(),
            referer: String::new(),
            cookie: String::new(),
            proxy: String::new(),
            report: "reports/audit.md".into(),
        }
    }
}

struct MergeForm {
    input_paths: String,
    output: String,
    mode_index: usize,
    width: u32,
    height: u32,
    background: String,
    blur_background: bool,
    watermark: String,
    logo: String,
}

impl Default for MergeForm {
    fn default() -> Self {
        Self {
            input_paths: String::new(),
            output: "merged.jpg".into(),
            mode_index: 0,
            width: 3840,
            height: 2160,
            background: "#111111".into(),
            blur_background: false,
            watermark: String::new(),
            logo: String::new(),
        }
    }
}

struct WatermarkForm {
    input: String,
    output: String,
    text: String,
    opacity: f32,
    font_size: u32,
    color: String,
    color_picker: egui::Color32,
    spacing_x: u32,
    spacing_y: u32,
    angle: f32,
}

impl Default for WatermarkForm {
    fn default() -> Self {
        Self {
            input: String::new(),
            output: "watermarked.jpg".into(),
            text: String::new(),
            opacity: 0.65,
            font_size: 42,
            color: "#666666".into(),
            color_picker: egui::Color32::from_rgb(102, 102, 102),
            spacing_x: 260,
            spacing_y: 180,
            angle: -28.0,
        }
    }
}

#[derive(Default)]
struct LibraryState {
    images: Vec<PathBuf>,
    selected: Option<usize>,
    manual_path: String,
}

#[derive(Default)]
struct PreviewCache {
    path: Option<PathBuf>,
    texture: Option<egui::TextureHandle>,
    size: [usize; 2],
    error: Option<String>,
}

enum TaskMessage {
    ScanFinished(std::result::Result<ScanSummary, String>),
    MergeFinished(std::result::Result<PathBuf, String>),
    WatermarkFinished(std::result::Result<PathBuf, String>),
}

impl eframe::App for WallpaperApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_task();

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(222.0)
            .frame(
                egui::Frame::none()
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::symmetric(18.0, 18.0)),
            )
            .show(ctx, |ui| self.draw_sidebar(ui));

        egui::TopBottomPanel::top("topbar")
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18.0, 12.0)),
            )
            .show(ctx, |ui| self.draw_topbar(ui));

        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18.0, 10.0)),
            )
            .show(ctx, |ui| self.draw_statusbar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18.0, 8.0)),
            )
            .show(ctx, |ui| match self.tab {
                Tab::Scan => self.draw_scan(ui),
                Tab::Library => self.draw_library(ui, ctx),
                Tab::Merge => self.draw_merge(ui, ctx),
                Tab::Watermark => self.draw_watermark(ui, ctx),
            });

        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(160));
        }
    }
}

impl WallpaperApp {
    fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Wallpaper")
                .size(24.0)
                .strong()
                .color(TEXT),
        );
        ui.label(
            egui::RichText::new("Studio")
                .size(24.0)
                .strong()
                .color(ACCENT),
        );
        ui.add_space(22.0);
        nav_item(ui, &mut self.tab, Tab::Scan, "扫描整理", "在线图片发现");
        nav_item(ui, &mut self.tab, Tab::Library, "壁纸库", "预览与桌面");
        nav_item(ui, &mut self.tab, Tab::Merge, "图片合成", "拼接与画布");
        nav_item(
            ui,
            &mut self.tab,
            Tab::Watermark,
            "图片水印",
            "透明文字标记",
        );
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            stat_pill(ui, &format!("{} 张图片", self.library.images.len()), ACCENT);
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Rust desktop app").color(MUTED));
        });
    }

    fn draw_topbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(page_title(self.tab))
                        .size(22.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(egui::RichText::new(page_subtitle(self.tab)).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.busy {
                    ui.spinner();
                }
                stat_pill(
                    ui,
                    if self.busy { "运行中" } else { "就绪" },
                    if self.busy { WARM } else { ACCENT },
                );
            });
        });
    }

    fn draw_statusbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(if self.status.is_empty() {
                    "等待操作"
                } else {
                    &self.status
                })
                .color(MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(self.scan.output.as_str())
                        .monospace()
                        .color(MUTED),
                );
            });
        });
    }

    fn draw_scan(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_enabled_ui(!self.busy, |ui| {
                ui.columns(2, |cols| {
                    cols[0].set_width(cols[0].available_width().min(560.0));
                    panel(&mut cols[0], "任务", |ui| {
                        field(ui, "目标 URL", &mut self.scan.url, "https://example.com");
                        field(ui, "输出目录", &mut self.scan.output, "wallpapers");
                        ui.horizontal_wrapped(|ui| {
                            number_u32(ui, "最低宽", &mut self.scan.min_width, 320..=16384);
                            number_u32(ui, "最低高", &mut self.scan.min_height, 240..=16384);
                            number_usize(ui, "扫描深度", &mut self.scan.depth, 0..=5);
                            number_usize(ui, "并发", &mut self.scan.concurrency, 1..=64);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.scan.landscape, "横屏优先");
                            ui.checkbox(&mut self.scan.classify, "分类存储");
                            ui.checkbox(&mut self.scan.dedupe, "Hash 去重");
                        });
                    });

                    panel(&mut cols[0], "过滤", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("域名规则");
                            egui::ComboBox::from_id_source("domain_mode")
                                .selected_text(domain_label(&self.scan.domain_mode))
                                .width(160.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.scan.domain_mode,
                                        DomainMode::SameSite,
                                        "仅当前站点",
                                    );
                                    ui.selectable_value(
                                        &mut self.scan.domain_mode,
                                        DomainMode::Any,
                                        "允许任意域名",
                                    );
                                    ui.selectable_value(
                                        &mut self.scan.domain_mode,
                                        DomainMode::AllowList,
                                        "仅白名单",
                                    );
                                });
                        });
                        field(
                            ui,
                            "允许域名",
                            &mut self.scan.allow_domains,
                            "cdn.example.com",
                        );
                        field(
                            ui,
                            "屏蔽域名",
                            &mut self.scan.block_domains,
                            "ads.example.com",
                        );
                        field(
                            ui,
                            "包含关键词",
                            &mut self.scan.include_keywords,
                            "wallpaper,4k",
                        );
                        field(
                            ui,
                            "排除关键词",
                            &mut self.scan.exclude_keywords,
                            "avatar,icon,thumbnail",
                        );
                        field(
                            ui,
                            "图片格式",
                            &mut self.scan.formats,
                            "jpg,jpeg,png,webp,avif,gif",
                        );
                    });

                    panel(&mut cols[1], "请求", |ui| {
                        field(ui, "User-Agent", &mut self.scan.user_agent, "Mozilla/5.0");
                        field(ui, "Referer", &mut self.scan.referer, "https://example.com");
                        field(ui, "Cookie", &mut self.scan.cookie, "");
                        field(ui, "Proxy", &mut self.scan.proxy, "http://127.0.0.1:7890");
                        ui.horizontal_wrapped(|ui| {
                            number_u64(ui, "超时秒", &mut self.scan.timeout_secs, 1..=300);
                            number_usize(ui, "重试", &mut self.scan.retries, 0..=10);
                            ui.label("最小 MB");
                            ui.add(
                                egui::DragValue::new(&mut self.scan.min_mb)
                                    .speed(0.1)
                                    .range(0.0..=200.0),
                            );
                        });
                        field(ui, "最大宽", &mut self.scan.max_width, "可选");
                        field(ui, "最大高", &mut self.scan.max_height, "可选");
                        field(ui, "最大 MB", &mut self.scan.max_mb, "可选");
                        field(ui, "报告路径", &mut self.scan.report, "reports/audit.md");
                    });

                    panel(&mut cols[1], "执行", |ui| {
                        ui.horizontal(|ui| {
                            if primary_button(ui, "开始扫描并保存") {
                                self.start_scan();
                            }
                            if ui.button("扫描输出目录").clicked() {
                                self.scan_output_dir();
                                self.tab = Tab::Library;
                            }
                        });
                        ui.add_space(8.0);
                        metric_row(
                            ui,
                            "最低分辨率",
                            &format!("{} x {}", self.scan.min_width, self.scan.min_height),
                        );
                        metric_row(ui, "输出目录", &self.scan.output);
                        metric_row(
                            ui,
                            "保存方式",
                            if self.scan.classify {
                                "分类目录"
                            } else {
                                "单目录"
                            },
                        );
                    });
                });
            });
        });
    }

    fn draw_library(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let selected_path = self
            .library
            .selected
            .and_then(|idx| self.library.images.get(idx).cloned());

        ui.columns(2, |cols| {
            cols[0].set_width(430.0);
            panel(&mut cols[0], "壁纸库", |ui| {
                field(
                    ui,
                    "手动图片路径",
                    &mut self.library.manual_path,
                    "D:\\wallpapers\\image.jpg",
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.button("加入列表").clicked()
                        && !self.library.manual_path.trim().is_empty()
                    {
                        self.library
                            .images
                            .push(PathBuf::from(self.library.manual_path.trim()));
                        self.library.selected = Some(self.library.images.len() - 1);
                    }
                    if ui.button("扫描输出目录").clicked() {
                        self.scan_output_dir();
                    }
                    if primary_button(ui, "设为桌面壁纸") {
                        self.set_selected_wallpaper();
                    }
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .max_height(500.0)
                    .show(ui, |ui| {
                        for (idx, path) in self.library.images.iter().enumerate() {
                            let selected = self.library.selected == Some(idx);
                            if image_row(ui, path, selected).clicked() {
                                self.library.selected = Some(idx);
                            }
                        }
                    });
            });

            panel(&mut cols[1], "预览", |ui| {
                if let Some(path) = selected_path {
                    self.preview_image(ui, ctx, &path, "选择图片后显示预览");
                    ui.add_space(10.0);
                    metric_row(
                        ui,
                        "文件",
                        path.file_name().and_then(|v| v.to_str()).unwrap_or("image"),
                    );
                    metric_row(ui, "路径", &path.display().to_string());
                } else {
                    empty_preview(ui, "暂无图片");
                }
            });
        });
    }

    fn draw_merge(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let first_input = first_path_from_lines(&self.merge.input_paths);
        ui.add_enabled_ui(!self.busy, |ui| {
            ui.columns(2, |cols| {
                cols[0].set_width(520.0);
                panel(&mut cols[0], "输入图片", |ui| {
                    ui.horizontal(|ui| {
                        ui.strong("图片路径");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("清空").clicked() {
                                self.merge.input_paths.clear();
                            }
                            if ui.button("选择多张").clicked() {
                                self.pick_merge_images();
                            }
                        });
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut self.merge.input_paths)
                            .desired_rows(9)
                            .desired_width(f32::INFINITY),
                    );
                });

                panel(&mut cols[0], "输出与画布", |ui| {
                    path_picker(
                        ui,
                        "输出文件",
                        &mut self.merge.output,
                        FilePickMode::SaveImage,
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label("模式");
                        egui::ComboBox::from_id_source("merge_mode")
                            .selected_text(
                                ["自动布局", "横向拼接", "九宫格", "自定义画布"]
                                    [self.merge.mode_index],
                            )
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.merge.mode_index, 0, "自动布局");
                                ui.selectable_value(&mut self.merge.mode_index, 1, "横向拼接");
                                ui.selectable_value(&mut self.merge.mode_index, 2, "九宫格");
                                ui.selectable_value(&mut self.merge.mode_index, 3, "自定义画布");
                            });
                        number_u32(ui, "画布宽", &mut self.merge.width, 1..=16384);
                        number_u32(ui, "画布高", &mut self.merge.height, 1..=16384);
                    });
                    field(ui, "背景色", &mut self.merge.background, "#111111");
                    field(ui, "Logo 路径", &mut self.merge.logo, "logo.png");
                    field(ui, "文字水印", &mut self.merge.watermark, "My Wallpaper");
                    ui.checkbox(&mut self.merge.blur_background, "模糊背景适配画布");
                    if primary_button(ui, "生成合成壁纸") {
                        self.start_merge();
                    }
                });

                panel(&mut cols[1], "输入预览", |ui| {
                    if let Some(path) = first_input {
                        self.preview_image(ui, ctx, &path, "第一张图片预览");
                    } else {
                        empty_preview(ui, "等待选择图片");
                    }
                    if !self.merge_result.is_empty() {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(&self.merge_result).color(MUTED));
                    }
                });
            });
        });
    }

    fn draw_watermark(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let input = optional_string(&self.watermark.input).map(PathBuf::from);
        ui.add_enabled_ui(!self.busy, |ui| {
            ui.columns(2, |cols| {
                cols[0].set_width(500.0);
                panel(&mut cols[0], "水印任务", |ui| {
                    path_picker(
                        ui,
                        "图片路径",
                        &mut self.watermark.input,
                        FilePickMode::OpenImage,
                    );
                    path_picker(
                        ui,
                        "输出文件",
                        &mut self.watermark.output,
                        FilePickMode::SaveImage,
                    );
                    field(ui, "水印文字", &mut self.watermark.text, "内部资料");
                    color_picker(
                        ui,
                        &mut self.watermark.color,
                        &mut self.watermark.color_picker,
                    );
                    ui.horizontal_wrapped(|ui| {
                        number_u32(ui, "字体", &mut self.watermark.font_size, 12..=180);
                        number_u32(ui, "横向间距", &mut self.watermark.spacing_x, 80..=1200);
                        number_u32(ui, "纵向间距", &mut self.watermark.spacing_y, 60..=1200);
                    });
                    slider(ui, "透明度", &mut self.watermark.opacity, 0.05..=1.0);
                    slider(ui, "倾斜角度", &mut self.watermark.angle, -75.0..=75.0);
                    if primary_button(ui, "添加水印") {
                        self.start_watermark();
                    }
                });

                panel(&mut cols[1], "图片预览", |ui| {
                    if let Some(path) = input {
                        self.preview_image(ui, ctx, &path, "水印图片预览");
                    } else {
                        empty_preview(ui, "等待选择图片");
                    }
                    if !self.merge_result.is_empty() {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(&self.merge_result).color(MUTED));
                    }
                });
            });
        });
    }

    fn preview_image(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        path: &PathBuf,
        fallback: &str,
    ) {
        self.ensure_preview(ctx, path);
        if let Some(texture) = &self.preview.texture {
            let available = egui::vec2(ui.available_width(), 420.0);
            let source = egui::vec2(self.preview.size[0] as f32, self.preview.size[1] as f32);
            let size = fit_size(source, available);
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.add(egui::Image::new((texture.id(), size)).rounding(egui::Rounding::same(8.0)));
            });
        } else {
            empty_preview(ui, self.preview.error.as_deref().unwrap_or(fallback));
        }
    }

    fn ensure_preview(&mut self, ctx: &egui::Context, path: &PathBuf) {
        if self.preview.path.as_ref() == Some(path) {
            return;
        }
        self.preview.path = Some(path.clone());
        self.preview.texture = None;
        self.preview.error = None;
        match image::open(path) {
            Ok(img) => {
                let (w, h) = img.dimensions();
                let rgba = img.to_rgba8();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    [w as usize, h as usize],
                    rgba.as_raw(),
                );
                self.preview.size = [w as usize, h as usize];
                self.preview.texture = Some(ctx.load_texture(
                    path.display().to_string(),
                    color_image,
                    egui::TextureOptions::LINEAR,
                ));
            }
            Err(err) => self.preview.error = Some(format!("预览失败：{err}")),
        }
    }

    fn start_scan(&mut self) {
        if self.scan.url.trim().is_empty() {
            self.status = "请输入目标 URL".into();
            return;
        }
        let config = self.scan_config();
        let (tx, rx) = mpsc::channel();
        self.task = Some(rx);
        self.busy = true;
        self.status = "正在扫描页面和下载图片".into();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new()
                .map_err(|err| err.to_string())
                .and_then(|runtime| {
                    runtime
                        .block_on(scanner::scan(config))
                        .map_err(|err| err.to_string())
                });
            let _ = tx.send(TaskMessage::ScanFinished(result));
        });
    }

    fn start_merge(&mut self) {
        let images: Vec<PathBuf> = self
            .merge
            .input_paths
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .collect();
        if images.is_empty() {
            self.status = "请至少输入一张图片".into();
            return;
        }
        let output = normalized_output_path(&self.merge.output);
        let mode = match self.merge.mode_index {
            1 => MergeMode::Horizontal,
            2 => MergeMode::Grid,
            3 => MergeMode::Canvas,
            _ => MergeMode::Auto,
        };
        let width = Some(self.merge.width.max(1));
        let height = Some(self.merge.height.max(1));
        let background = self.merge.background.clone();
        let blur = self.merge.blur_background;
        let watermark = optional_string(&self.merge.watermark);
        let logo = optional_string(&self.merge.logo).map(PathBuf::from);
        let (tx, rx) = mpsc::channel();
        self.task = Some(rx);
        self.busy = true;
        self.status = "正在生成合成壁纸".into();
        self.merge_result.clear();
        thread::spawn(move || {
            let result = image_processor::merge(
                images,
                output.clone(),
                mode,
                width,
                height,
                background,
                blur,
                watermark,
                logo,
            )
            .map(|_| output)
            .map_err(|err| err.to_string());
            let _ = tx.send(TaskMessage::MergeFinished(result));
        });
    }

    fn pick_merge_images(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("图片", &["jpg", "jpeg", "png", "webp", "bmp", "gif"])
            .pick_files()
        {
            let mut lines: Vec<String> = self
                .merge
                .input_paths
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect();
            for path in paths {
                lines.push(path.display().to_string());
            }
            self.merge.input_paths = lines.join("\n");
            self.status = format!("已选择 {} 张图片", lines.len());
        }
    }

    fn start_watermark(&mut self) {
        let input = optional_string(&self.watermark.input).map(PathBuf::from);
        let text = optional_string(&self.watermark.text);
        let Some(input) = input else {
            self.status = "请输入图片路径".into();
            self.merge_result = "请输入图片路径".into();
            return;
        };
        let Some(text) = text else {
            self.status = "请输入水印文字".into();
            self.merge_result = "请输入水印文字".into();
            return;
        };
        let output = normalized_output_path(&self.watermark.output);
        let opacity = self.watermark.opacity;
        let font_size = self.watermark.font_size;
        let color = self.watermark.color.clone();
        let spacing_x = self.watermark.spacing_x;
        let spacing_y = self.watermark.spacing_y;
        let angle = self.watermark.angle;
        let (tx, rx) = mpsc::channel();
        self.task = Some(rx);
        self.busy = true;
        self.status = "正在添加水印".into();
        self.merge_result = format!(
            "正在添加水印\n输入：{}\n输出：{}",
            input.display(),
            output.display()
        );
        thread::spawn(move || {
            let result = image_processor::watermark_image(
                input,
                output.clone(),
                text,
                opacity,
                spacing_x,
                spacing_y,
                angle,
                font_size,
                color,
            )
            .map(|_| output)
            .map_err(|err| err.to_string());
            let _ = tx.send(TaskMessage::WatermarkFinished(result));
        });
    }

    fn poll_task(&mut self) {
        if let Some(rx) = &self.task {
            if let Ok(message) = rx.try_recv() {
                self.busy = false;
                self.task = None;
                match message {
                    TaskMessage::ScanFinished(Ok(summary)) => {
                        self.status = format!(
                            "完成：扫描 {} 页，发现 {} 张，保存 {} 张，跳过 {} 张",
                            summary.pages_scanned,
                            summary.candidates_found,
                            summary.saved,
                            summary.skipped
                        );
                        self.library.images =
                            summary.images.iter().map(|img| img.path.clone()).collect();
                        self.library.selected = if self.library.images.is_empty() {
                            None
                        } else {
                            Some(0)
                        };
                        self.preview = PreviewCache::default();
                        self.tab = Tab::Library;
                    }
                    TaskMessage::ScanFinished(Err(err)) => self.status = format!("扫描失败：{err}"),
                    TaskMessage::MergeFinished(Ok(path)) => {
                        self.status = format!("合成完成：{}", path.display());
                        self.merge_result = format!("合成完成\n输出文件：{}", path.display());
                        self.library.images.push(path);
                        self.library.selected = Some(self.library.images.len() - 1);
                        self.preview = PreviewCache::default();
                    }
                    TaskMessage::MergeFinished(Err(err)) => {
                        self.status = format!("合成失败：{err}");
                        self.merge_result = format!("合成失败\n{err}");
                    }
                    TaskMessage::WatermarkFinished(Ok(path)) => {
                        self.status = format!("水印完成：{}", path.display());
                        self.merge_result = format!("水印完成\n输出文件：{}", path.display());
                        self.library.images.push(path);
                        self.library.selected = Some(self.library.images.len() - 1);
                        self.preview = PreviewCache::default();
                    }
                    TaskMessage::WatermarkFinished(Err(err)) => {
                        self.status = format!("水印失败：{err}");
                        self.merge_result = format!("水印失败\n{err}");
                    }
                }
            }
        }
    }

    fn scan_config(&self) -> ScanConfig {
        ScanConfig {
            start_url: self.scan.url.trim().into(),
            depth: self.scan.depth,
            concurrency: self.scan.concurrency.max(1),
            min_width: self.scan.min_width,
            min_height: self.scan.min_height,
            max_width: parse_optional_u32(&self.scan.max_width),
            max_height: parse_optional_u32(&self.scan.max_height),
            min_bytes: (self.scan.min_mb * 1024.0 * 1024.0) as u64,
            max_bytes: parse_optional_f32(&self.scan.max_mb).map(|v| (v * 1024.0 * 1024.0) as u64),
            formats: split_csv(&self.scan.formats),
            landscape: self.scan.landscape,
            include_keywords: split_csv(&self.scan.include_keywords),
            exclude_keywords: split_csv(&self.scan.exclude_keywords),
            domain_mode: self.scan.domain_mode.clone(),
            allow_domains: split_csv(&self.scan.allow_domains),
            block_domains: split_csv(&self.scan.block_domains),
            request: RequestConfig {
                user_agent: optional_string(&self.scan.user_agent),
                referer: optional_string(&self.scan.referer),
                cookie: optional_string(&self.scan.cookie),
                timeout_secs: self.scan.timeout_secs,
                retries: self.scan.retries,
                proxy: optional_string(&self.scan.proxy),
            },
            storage: StorageConfig {
                output: PathBuf::from(self.scan.output.trim()),
                classify: self.scan.classify,
                dedupe: self.scan.dedupe,
                naming: "{site}_{width}x{height}_{timestamp}_{hash}".into(),
            },
            report: optional_string(&self.scan.report).map(PathBuf::from),
        }
    }

    fn scan_output_dir(&mut self) {
        let root = PathBuf::from(self.scan.output.trim());
        self.library.images = scan_image_files(&root);
        self.library.selected = if self.library.images.is_empty() {
            None
        } else {
            Some(0)
        };
        self.preview = PreviewCache::default();
        self.status = format!("扫描到 {} 张图片", self.library.images.len());
    }

    fn set_selected_wallpaper(&mut self) {
        let path = self
            .library
            .selected
            .and_then(|idx| self.library.images.get(idx).cloned())
            .or_else(|| optional_string(&self.library.manual_path).map(PathBuf::from));
        match path {
            Some(path) => match desktop::set_wallpaper(&path) {
                Ok(()) => self.status = format!("已设置桌面壁纸：{}", path.display()),
                Err(err) => self.status = format!("设置桌面壁纸失败：{err}"),
            },
            None => self.status = "请先选择或输入一张图片".into(),
        }
    }
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect()
}

fn optional_string(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn normalized_output_path(value: &str) -> PathBuf {
    let trimmed = value.trim();
    let path = if trimmed.is_empty() {
        PathBuf::from("merged.jpg")
    } else {
        PathBuf::from(trimmed)
    };
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn parse_optional_u32(value: &str) -> Option<u32> {
    value.trim().parse().ok()
}

fn parse_optional_f32(value: &str) -> Option<f32> {
    value.trim().parse().ok()
}

fn domain_label(mode: &DomainMode) -> &'static str {
    match mode {
        DomainMode::SameSite => "仅当前站点",
        DomainMode::Any => "允许任意域名",
        DomainMode::AllowList => "仅白名单",
    }
}

fn scan_image_files(root: &PathBuf) -> Vec<PathBuf> {
    let mut out = Vec::new();
    scan_image_files_inner(root, &mut out);
    out.sort();
    out
}

fn scan_image_files_inner(path: &PathBuf, out: &mut Vec<PathBuf>) {
    let Ok(read_dir) = std::fs::read_dir(path) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_image_files_inner(&path, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "avif" | "gif"
            ) {
                out.push(path);
            }
        }
    }
}

fn first_path_from_lines(value: &str) -> Option<PathBuf> {
    value
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(PathBuf::from)
}

fn fit_size(source: egui::Vec2, max: egui::Vec2) -> egui::Vec2 {
    if source.x <= 0.0 || source.y <= 0.0 {
        return max;
    }
    let scale = (max.x / source.x).min(max.y / source.y).min(1.0);
    egui::vec2((source.x * scale).max(1.0), (source.y * scale).max(1.0))
}

fn nav_item(ui: &mut egui::Ui, tab: &mut Tab, value: Tab, title: &str, subtitle: &str) {
    let selected = *tab == value;
    let fill = if selected {
        egui::Color32::from_rgb(227, 243, 241)
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if selected {
        egui::Stroke::new(1.0, ACCENT)
    } else {
        egui::Stroke::NONE
    };
    let response = egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_min_width(174.0);
            ui.label(egui::RichText::new(title).strong().color(if selected {
                ACCENT_DARK
            } else {
                TEXT
            }));
            ui.label(egui::RichText::new(subtitle).size(12.0).color(MUTED));
        })
        .response
        .interact(egui::Sense::click());
    if response.clicked() {
        *tab = value;
    }
    ui.add_space(6.0);
}

fn page_title(tab: Tab) -> &'static str {
    match tab {
        Tab::Scan => "扫描整理",
        Tab::Library => "本地壁纸库",
        Tab::Merge => "图片合成",
        Tab::Watermark => "图片水印",
    }
}

fn page_subtitle(tab: Tab) -> &'static str {
    match tab {
        Tab::Scan => "解析页面、过滤高清图片并分类保存",
        Tab::Library => "浏览本地壁纸并设置桌面",
        Tab::Merge => "生成多屏拼接、网格或自定义画布",
        Tab::Watermark => "给单张图片添加透明文字水印",
    }
}

fn panel<R>(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let response = egui::Frame::none()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(16.0, 14.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(title).size(15.0).strong().color(TEXT));
            ui.add_space(10.0);
            add_contents(ui)
        });
    ui.add_space(12.0);
    response.inner
}

fn field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        let edit = egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY);
        ui.add_sized([ui.available_width(), 32.0], edit);
    });
    ui.add_space(6.0);
}

fn path_picker(ui: &mut egui::Ui, label: &str, value: &mut String, mode: FilePickMode) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        ui.horizontal(|ui| {
            let hint = match mode {
                FilePickMode::OpenImage => "选择或粘贴原图路径",
                FilePickMode::SaveImage => "选择输出文件路径",
            };
            ui.add_sized(
                [ui.available_width() - 92.0, 32.0],
                egui::TextEdit::singleline(value).hint_text(hint),
            );
            let button_text = match mode {
                FilePickMode::OpenImage => "选择",
                FilePickMode::SaveImage => "保存",
            };
            if ui
                .add_sized([78.0, 32.0], egui::Button::new(button_text))
                .clicked()
            {
                let picked = match mode {
                    FilePickMode::OpenImage => rfd::FileDialog::new()
                        .add_filter("图片", &["jpg", "jpeg", "png", "webp", "bmp", "gif"])
                        .pick_file(),
                    FilePickMode::SaveImage => rfd::FileDialog::new()
                        .add_filter("JPEG", &["jpg", "jpeg"])
                        .add_filter("PNG", &["png"])
                        .add_filter("WebP", &["webp"])
                        .set_file_name(default_watermark_name(value))
                        .save_file(),
                };
                if let Some(path) = picked {
                    *value = path.display().to_string();
                }
            }
        });
    });
    ui.add_space(8.0);
}

#[derive(Clone, Copy)]
enum FilePickMode {
    OpenImage,
    SaveImage,
}

fn default_watermark_name(value: &str) -> String {
    let path = PathBuf::from(value.trim());
    let stem = path
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("watermarked");
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("jpg");
    format!("{stem}_水印.{ext}")
}

fn number_u32(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        ui.add_sized(
            [92.0, 30.0],
            egui::DragValue::new(value).speed(10.0).range(range),
        );
    });
}

fn number_usize(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        ui.add_sized([78.0, 30.0], egui::DragValue::new(value).range(range));
    });
}

fn number_u64(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u64,
    range: std::ops::RangeInclusive<u64>,
) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
        ui.add_sized([78.0, 30.0], egui::DragValue::new(value).range(range));
    });
}

fn slider(ui: &mut egui::Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(
            egui::Slider::new(value, range)
                .show_value(true)
                .trailing_fill(true),
        );
    });
}

fn color_picker(ui: &mut egui::Ui, color_code: &mut String, color_picker: &mut egui::Color32) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("字体颜色").size(12.0).color(MUTED));
            let response = ui.add_sized([160.0, 32.0], egui::TextEdit::singleline(color_code));
            if response.changed() {
                if let Some(parsed) = parse_hex_color(color_code) {
                    *color_picker = parsed;
                }
            }
        });
        let before = *color_picker;
        ui.color_edit_button_srgba(color_picker);
        if *color_picker != before {
            *color_code = format!(
                "#{:02X}{:02X}{:02X}",
                color_picker.r(),
                color_picker.g(),
                color_picker.b()
            );
        }
    });
    ui.add_space(8.0);
}

fn parse_hex_color(value: &str) -> Option<egui::Color32> {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some(egui::Color32::from_rgb(
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    ))
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> bool {
    ui.add_sized(
        [150.0, 36.0],
        egui::Button::new(
            egui::RichText::new(text)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(ACCENT),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

fn stat_pill(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgba_premultiplied(
            color.r(),
            color.g(),
            color.b(),
            28,
        ))
        .stroke(egui::Stroke::new(1.0, color))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(10.0, 5.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(color).strong());
        });
}

fn metric_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).color(TEXT).monospace());
        });
    });
}

fn image_row(ui: &mut egui::Ui, path: &PathBuf, selected: bool) -> egui::Response {
    let fill = if selected {
        egui::Color32::from_rgb(231, 244, 242)
    } else {
        SURFACE_ALT
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(
            1.0,
            if selected { ACCENT } else { BORDER },
        ))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("image");
            ui.label(egui::RichText::new(name).strong().color(TEXT));
            ui.label(
                egui::RichText::new(path.display().to_string())
                    .size(11.0)
                    .color(MUTED),
            );
        })
        .response
        .interact(egui::Sense::click())
}

fn empty_preview(ui: &mut egui::Ui, text: &str) {
    let size = egui::vec2(ui.available_width(), 360.0);
    egui::Frame::none()
        .fill(SURFACE_ALT)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .rounding(8.0)
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                size,
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    ui.label(egui::RichText::new(text).color(MUTED).strong());
                },
            );
        });
}
