use anyhow::{anyhow, Result};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::config::{ScanConfig, DomainMode, MergeMode, RequestConfig, StorageConfig};
use crate::scanner;
use crate::desktop;
use crate::image_processor;
use crate::report::ScanSummary;

pub fn run_gui() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 760.0]).with_min_inner_size([860.0, 620.0]),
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
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size = egui::vec2(40.0, 32.0);
    style.visuals = egui::Visuals::light();
    style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(245, 247, 250);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(252, 253, 255);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(235, 242, 255);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(202, 211, 224));
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(92, 139, 236));
    style.visuals.window_shadow = egui::epaint::Shadow::NONE;
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(58, 111, 230);
    style.visuals.panel_fill = egui::Color32::from_rgb(241, 244, 248);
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
            fonts.font_data.insert("cjk".into(), egui::FontData::from_owned(bytes));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().insert(0, "cjk".into());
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

enum TaskMessage {
    ScanFinished(std::result::Result<ScanSummary, String>),
    MergeFinished(std::result::Result<PathBuf, String>),
    WatermarkFinished(std::result::Result<PathBuf, String>),
}

impl eframe::App for WallpaperApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_task();
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let color = if self.busy { egui::Color32::from_rgb(220, 126, 32) } else { egui::Color32::from_rgb(42, 132, 78) };
                ui.colored_label(color, if self.busy { "● 运行中" } else { "● 就绪" });
                ui.separator();
                ui.label(if self.status.is_empty() { "等待操作" } else { &self.status });
            });
            ui.add_space(2.0);
        });

        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(188.0)
            .show(ctx, |ui| {
                ui.add_space(14.0);
                ui.heading("Wallpaper");
                ui.label("壁纸整理与处理");
                ui.add_space(18.0);
                nav_item(ui, &mut self.tab, Tab::Scan, "扫描整理", "从网页发现高清图片");
                nav_item(ui, &mut self.tab, Tab::Library, "壁纸库", "管理并设置桌面壁纸");
                nav_item(ui, &mut self.tab, Tab::Merge, "图片合成", "拼接多屏与画布适配");
                nav_item(ui, &mut self.tab, Tab::Watermark, "图片水印", "给单张图片添加水印");
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(format!("本地图片：{} 张", self.library.images.len()));
                    ui.label("纯 Rust GUI");
                });
            });

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading(page_title(self.tab));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.busy {
                        ui.spinner();
                    }
                    ui.label(page_subtitle(self.tab));
                });
            });
            ui.add_space(8.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Scan => self.draw_scan(ui),
            Tab::Library => self.draw_library(ui),
            Tab::Merge => self.draw_merge(ui),
            Tab::Watermark => self.draw_watermark(ui),
        });

        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}

impl WallpaperApp {
    fn draw_scan(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_enabled_ui(!self.busy, |ui| {
                section(ui, "基础任务", |ui| {
                    field(ui, "目标 URL", &mut self.scan.url);
                    field(ui, "输出目录", &mut self.scan.output);
                    ui.horizontal(|ui| {
                        small_number(ui, "最低宽", &mut self.scan.min_width, 10.0, 320..=16384);
                        small_number(ui, "最低高", &mut self.scan.min_height, 10.0, 240..=16384);
                        small_number_usize(ui, "扫描深度", &mut self.scan.depth, 0..=5);
                        small_number_usize(ui, "并发下载", &mut self.scan.concurrency, 1..=64);
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.scan.landscape, "横屏优先");
                        ui.checkbox(&mut self.scan.classify, "自动分类存储");
                        ui.checkbox(&mut self.scan.dedupe, "Hash 去重");
                    });
                });

                section(ui, "过滤与域名", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("域名规则");
                        egui::ComboBox::from_id_source("domain_mode")
                            .selected_text(domain_label(&self.scan.domain_mode))
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.scan.domain_mode, DomainMode::SameSite, "仅当前站点");
                                ui.selectable_value(&mut self.scan.domain_mode, DomainMode::Any, "允许任意域名");
                                ui.selectable_value(&mut self.scan.domain_mode, DomainMode::AllowList, "仅白名单");
                            });
                    });
                    two_columns(ui, |ui| field(ui, "允许域名", &mut self.scan.allow_domains), |ui| field(ui, "屏蔽域名", &mut self.scan.block_domains));
                    two_columns(ui, |ui| field(ui, "包含关键词", &mut self.scan.include_keywords), |ui| field(ui, "排除关键词", &mut self.scan.exclude_keywords));
                    field(ui, "图片格式", &mut self.scan.formats);
                });

                section(ui, "高级请求", |ui| {
                    two_columns(ui, |ui| field(ui, "User-Agent", &mut self.scan.user_agent), |ui| field(ui, "Referer", &mut self.scan.referer));
                    two_columns(ui, |ui| field(ui, "Cookie", &mut self.scan.cookie), |ui| field(ui, "Proxy", &mut self.scan.proxy));
                    ui.horizontal(|ui| {
                        small_number_u64(ui, "超时秒", &mut self.scan.timeout_secs, 1..=300);
                        small_number_usize(ui, "重试次数", &mut self.scan.retries, 0..=10);
                        ui.label("最小 MB");
                        ui.add(egui::DragValue::new(&mut self.scan.min_mb).speed(0.1).range(0.0..=200.0));
                    });
                    two_columns(ui, |ui| field(ui, "最大宽", &mut self.scan.max_width), |ui| field(ui, "最大高", &mut self.scan.max_height));
                    two_columns(ui, |ui| field(ui, "最大 MB", &mut self.scan.max_mb), |ui| field(ui, "报告路径", &mut self.scan.report));
                });

                ui.add_space(8.0);
                if primary_button(ui, "开始扫描并保存壁纸").clicked() {
                    self.start_scan();
                }
            });
        });
    }

    fn draw_library(&mut self, ui: &mut egui::Ui) {
        section(ui, "壁纸操作", |ui| {
            field(ui, "手动图片路径", &mut self.library.manual_path);
            ui.horizontal(|ui| {
                if ui.button("加入列表").clicked() && !self.library.manual_path.trim().is_empty() {
                    self.library.images.push(PathBuf::from(self.library.manual_path.trim()));
                }
                if ui.button("扫描输出目录").clicked() {
                    self.scan_output_dir();
                }
                if primary_button(ui, "设为桌面壁纸").clicked() {
                    self.set_selected_wallpaper();
                }
            });
        });
        section(ui, "图片列表", |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("共 {} 张", self.library.images.len()));
                if let Some(idx) = self.library.selected {
                    if let Some(path) = self.library.images.get(idx) {
                        ui.separator();
                        ui.label(format!("已选择：{}", path.file_name().and_then(|v| v.to_str()).unwrap_or("图片")));
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                for (idx, path) in self.library.images.iter().enumerate() {
                    let selected = self.library.selected == Some(idx);
                    let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("image");
                    if ui.selectable_label(selected, format!("{name}\n{}", path.display())).clicked() {
                        self.library.selected = Some(idx);
                    }
                }
            });
        });
    }

    fn draw_merge(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(!self.busy, |ui| {
            section(ui, "输入图片", |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(248, 250, 253))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 222, 235)))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.strong("每行一个图片路径");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if secondary_blue_button(ui, "选择多张", [104.0, 32.0]).clicked() {
                                    self.pick_merge_images();
                                }
                                if ui.button("清空").clicked() {
                                    self.merge.input_paths.clear();
                                }
                            });
                        });
                        ui.add_space(6.0);
                        styled_multiline_input(ui, &mut self.merge.input_paths, 8);
                    });
            });
            section(ui, "输出与画布", |ui| {
                path_picker(ui, "输出文件", &mut self.merge.output, FilePickMode::SaveImage);
                ui.horizontal(|ui| {
                    ui.label("合成模式");
                    egui::ComboBox::from_id_source("merge_mode")
                        .selected_text(["自动布局", "横向拼接", "九宫格", "自定义画布"][self.merge.mode_index])
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.merge.mode_index, 0, "自动布局");
                            ui.selectable_value(&mut self.merge.mode_index, 1, "横向拼接");
                            ui.selectable_value(&mut self.merge.mode_index, 2, "九宫格");
                            ui.selectable_value(&mut self.merge.mode_index, 3, "自定义画布");
                        });
                    small_number(ui, "画布宽", &mut self.merge.width, 10.0, 1..=16384);
                    small_number(ui, "画布高", &mut self.merge.height, 10.0, 1..=16384);
                });
                two_columns(ui, |ui| field(ui, "背景色", &mut self.merge.background), |ui| field(ui, "Logo 路径", &mut self.merge.logo));
                field(ui, "文字水印", &mut self.merge.watermark);
                ui.checkbox(&mut self.merge.blur_background, "模糊背景适配画布");
            });
            if primary_button(ui, "生成合成壁纸").clicked() {
                self.start_merge();
            }
            if !self.merge_result.is_empty() {
                ui.add_space(8.0);
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(246, 249, 255))
                    .rounding(6.0)
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(&self.merge_result);
                    });
            }
        });
    }

    fn draw_watermark(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(!self.busy, |ui| {
            section(ui, "水印任务", |ui| {
                path_picker(ui, "图片路径", &mut self.watermark.input, FilePickMode::OpenImage);
                path_picker(ui, "输出文件", &mut self.watermark.output, FilePickMode::SaveImage);
            });
            section(ui, "水印样式", |ui| {
                field(ui, "水印名称", &mut self.watermark.text);
                section_color_picker(ui, &mut self.watermark.color, &mut self.watermark.color_picker);
                ui.vertical(|ui| {
                    ui.small("字体大小 px");
                    ui.add(egui::DragValue::new(&mut self.watermark.font_size).speed(1).range(12..=180));
                });
                watermark_slider_f32(ui, "透明度", &mut self.watermark.opacity, 0.05..=1.0, "{:.2}");
                watermark_slider_f32(ui, "倾斜角度", &mut self.watermark.angle, -75.0..=75.0, "{:.0}°");
                ui.horizontal(|ui| {
                    small_number(ui, "横向间距", &mut self.watermark.spacing_x, 5.0, 80..=1200);
                    small_number(ui, "纵向间距", &mut self.watermark.spacing_y, 5.0, 60..=1200);
                });
            });
            section(ui, "执行", |ui| {
                ui.add_space(8.0);
                if primary_button(ui, "给图片加水印").clicked() {
                    self.start_watermark();
                }
            });
            if !self.merge_result.is_empty() {
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(246, 249, 255))
                    .rounding(6.0)
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(&self.merge_result);
                    });
            }
        });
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
                .and_then(|runtime| runtime.block_on(scanner::scan(config)).map_err(|err| err.to_string()));
            let _ = tx.send(TaskMessage::ScanFinished(result));
        });
    }

    fn start_merge(&mut self) {
        let images: Vec<PathBuf> = self.merge.input_paths.lines().map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from).collect();
        if images.is_empty() {
            self.status = "请至少输入一张图片".into();
            return;
        }
        let output = normalized_output_path(&self.merge.output);
        let mode = match self.merge.mode_index { 1 => MergeMode::Horizontal, 2 => MergeMode::Grid, 3 => MergeMode::Canvas, _ => MergeMode::Auto };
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
            let result = image_processor::merge(images, output.clone(), mode, width, height, background, blur, watermark, logo)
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
            self.status = "请输入水印名称".into();
            self.merge_result = "请输入水印名称".into();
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
        self.merge_result = format!("正在添加水印\n输入：{}\n输出：{}", input.display(), output.display());
        thread::spawn(move || {
            let result = image_processor::watermark_image(input, output.clone(), text, opacity, spacing_x, spacing_y, angle, font_size, color)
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
                        self.status = format!("完成：扫描 {} 页，发现 {} 张，保存 {} 张，跳过 {} 张", summary.pages_scanned, summary.candidates_found, summary.saved, summary.skipped);
                        self.library.images = summary.images.iter().map(|img| img.path.clone()).collect();
                        self.library.selected = if self.library.images.is_empty() { None } else { Some(0) };
                        self.tab = Tab::Library;
                    }
                    TaskMessage::ScanFinished(Err(err)) => self.status = format!("扫描失败：{err}"),
                    TaskMessage::MergeFinished(Ok(path)) => {
                        self.status = format!("合成完成：{}", path.display());
                        self.merge_result = format!("合成完成\n输出文件：{}", path.display());
                        self.library.images.push(path);
                        self.library.selected = Some(self.library.images.len() - 1);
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
        self.library.selected = if self.library.images.is_empty() { None } else { Some(0) };
        self.status = format!("扫描到 {} 张图片", self.library.images.len());
    }

    fn set_selected_wallpaper(&mut self) {
        let path = self.library.selected.and_then(|idx| self.library.images.get(idx).cloned()).or_else(|| optional_string(&self.library.manual_path).map(PathBuf::from));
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
    value.split(',').map(str::trim).filter(|v| !v.is_empty()).map(str::to_string).collect()
}

fn optional_string(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
}

fn normalized_output_path(value: &str) -> PathBuf {
    let trimmed = value.trim();
    let path = if trimmed.is_empty() { PathBuf::from("merged.jpg") } else { PathBuf::from(trimmed) };
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(path)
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
    let Ok(read_dir) = std::fs::read_dir(path) else { return; };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_image_files_inner(&path, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp" | "avif" | "gif") {
                out.push(path);
            }
        }
    }
}

fn nav_item(ui: &mut egui::Ui, tab: &mut Tab, value: Tab, title: &str, subtitle: &str) {
    let selected = *tab == value;
    let response = egui::Frame::none()
        .fill(if selected { egui::Color32::from_rgb(224, 234, 255) } else { egui::Color32::TRANSPARENT })
        .rounding(6.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_min_width(150.0);
            ui.vertical(|ui| {
                ui.strong(title);
                ui.small(subtitle);
            });
        })
        .response
        .interact(egui::Sense::click());
    if response.clicked() {
        *tab = value;
    }
    ui.add_space(4.0);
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
        Tab::Scan => "解析网页、过滤高清图片并分类保存",
        Tab::Library => "扫描本地图片并设置为桌面壁纸",
        Tab::Merge => "生成多屏拼接、九宫格或自定义画布",
        Tab::Watermark => "给单张图片添加透明文字水印",
    }
}

fn section<R>(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let response = egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(255, 255, 255))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.strong(title);
            ui.add_space(6.0);
            add_contents(ui)
        });
    ui.add_space(10.0);
    response.inner
}

fn field(ui: &mut egui::Ui, label: &str, value: &mut String) {
    input_panel(ui, label, |ui| {
        styled_text_input(ui, value, ui.available_width(), None);
    });
}

fn input_panel(ui: &mut egui::Ui, label: &str, add_input: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(248, 250, 253))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 222, 235)))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(42.0);
                ui.add_sized([86.0, 28.0], egui::Label::new(egui::RichText::new(label).strong()));
                add_input(ui);
            });
        });
    ui.add_space(8.0);
}

fn styled_text_input(ui: &mut egui::Ui, value: &mut String, width: f32, hint: Option<&str>) -> egui::Response {
    let old_visuals = ui.ctx().style().visuals.clone();
    let mut style = (*ui.ctx().style()).clone();
    let input_fill = egui::Color32::from_rgb(232, 242, 255);
    let input_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(120, 150, 190));
    style.visuals.widgets.inactive.bg_fill = input_fill;
    style.visuals.widgets.inactive.bg_stroke = input_stroke;
    style.visuals.widgets.hovered.bg_fill = input_fill;
    style.visuals.widgets.hovered.bg_stroke = input_stroke;
    style.visuals.widgets.active.bg_fill = input_fill;
    style.visuals.widgets.active.bg_stroke = input_stroke;
    ui.ctx().set_style(style);

    let mut edit = egui::TextEdit::singleline(value).margin(egui::vec2(9.0, 6.0));
    if let Some(hint) = hint {
        edit = edit.hint_text(hint);
    }
    let response = ui.add_sized([width, 32.0], edit);

    let mut restore = (*ui.ctx().style()).clone();
    restore.visuals = old_visuals;
    ui.ctx().set_style(restore);
    response
}

fn styled_multiline_input(ui: &mut egui::Ui, value: &mut String, rows: usize) -> egui::Response {
    let old_visuals = ui.ctx().style().visuals.clone();
    let mut style = (*ui.ctx().style()).clone();
    let input_fill = egui::Color32::from_rgb(232, 242, 255);
    let input_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(120, 150, 190));
    style.visuals.widgets.inactive.bg_fill = input_fill;
    style.visuals.widgets.inactive.bg_stroke = input_stroke;
    style.visuals.widgets.hovered.bg_fill = input_fill;
    style.visuals.widgets.hovered.bg_stroke = input_stroke;
    style.visuals.widgets.active.bg_fill = input_fill;
    style.visuals.widgets.active.bg_stroke = input_stroke;
    ui.ctx().set_style(style);

    let response = ui.add(
        egui::TextEdit::multiline(value)
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .margin(egui::vec2(9.0, 8.0)),
    );

    let mut restore = (*ui.ctx().style()).clone();
    restore.visuals = old_visuals;
    ui.ctx().set_style(restore);
    response
}

#[derive(Clone, Copy)]
enum FilePickMode {
    OpenImage,
    SaveImage,
}

fn path_picker(ui: &mut egui::Ui, label: &str, value: &mut String, mode: FilePickMode) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(248, 250, 253))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 222, 235)))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(42.0);
                ui.add_sized([78.0, 28.0], egui::Label::new(egui::RichText::new(label).strong()));
                let available = ui.available_width();
                let button_width = 104.0;
                let edit_width = (available - button_width - 12.0).max(260.0);
                let hint = match mode {
                    FilePickMode::OpenImage => "选择或粘贴原图路径",
                    FilePickMode::SaveImage => "选择输出文件路径",
                };
                styled_text_input(ui, value, edit_width, Some(hint));
                let button_text = match mode {
                    FilePickMode::OpenImage => "选择图片",
                    FilePickMode::SaveImage => "保存到",
                };
                if secondary_blue_button(ui, button_text, [button_width, 32.0]).clicked() {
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

fn default_watermark_name(value: &str) -> String {
    let path = PathBuf::from(value.trim());
    let stem = path.file_stem().and_then(|v| v.to_str()).unwrap_or("watermarked");
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("jpg");
    format!("{stem}_水印.{ext}")
}

fn two_columns<R1, R2>(
    ui: &mut egui::Ui,
    left: impl FnOnce(&mut egui::Ui) -> R1,
    right: impl FnOnce(&mut egui::Ui) -> R2,
) {
    ui.columns(2, |columns| {
        left(&mut columns[0]);
        right(&mut columns[1]);
    });
}

fn small_number(ui: &mut egui::Ui, label: &str, value: &mut u32, speed: f64, range: std::ops::RangeInclusive<u32>) {
    ui.label(label);
    ui.add(egui::DragValue::new(value).speed(speed).range(range));
}

fn small_number_usize(ui: &mut egui::Ui, label: &str, value: &mut usize, range: std::ops::RangeInclusive<usize>) {
    ui.label(label);
    ui.add(egui::DragValue::new(value).range(range));
}

fn small_number_u64(ui: &mut egui::Ui, label: &str, value: &mut u64, range: std::ops::RangeInclusive<u64>) {
    ui.label(label);
    ui.add(egui::DragValue::new(value).range(range));
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add_sized(
        [220.0, 38.0],
        egui::Button::new(egui::RichText::new(text).color(egui::Color32::WHITE).strong())
            .fill(egui::Color32::from_rgb(58, 111, 230)),
    )
}

fn secondary_blue_button(ui: &mut egui::Ui, text: &str, size: [f32; 2]) -> egui::Response {
    ui.add_sized(
        size,
        egui::Button::new(egui::RichText::new(text).color(egui::Color32::WHITE).strong())
            .fill(egui::Color32::from_rgb(70, 126, 235)),
    )
}

fn watermark_slider_f32(ui: &mut egui::Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, format: &str) {
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        ui.label(label);
        let display = if format == "{:.0}°" {
            format!("{:.0}°", *value)
        } else {
            format!("{:.2}", *value)
        };
        ui.add_sized(
            [360.0, 28.0],
            egui::Slider::new(value, range).show_value(false).trailing_fill(true),
        );
        ui.monospace(display);
        ui.add(egui::DragValue::new(value).speed(0.02).fixed_decimals(2));
    });
}

fn section_color_picker(ui: &mut egui::Ui, color_code: &mut String, color_picker: &mut egui::Color32) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(248, 250, 253))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 222, 235)))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(42.0);
                ui.add_sized([86.0, 28.0], egui::Label::new(egui::RichText::new("字体颜色").strong()));
                let response = styled_text_input(ui, color_code, 160.0, None);
            if response.changed() {
                if let Some(parsed) = parse_hex_color(color_code) {
                    *color_picker = parsed;
                }
            }
                let before = *color_picker;
                ui.color_edit_button_srgba(color_picker);
                if *color_picker != before {
                    *color_code = format!("#{:02X}{:02X}{:02X}", color_picker.r(), color_picker.g(), color_picker.b());
                }
                ui.label("颜色盘");
            });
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



