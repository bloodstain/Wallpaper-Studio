# Wallpaper Studio

一个纯 Rust 实现的壁纸扫描、下载、整理和图片处理工具。项目同时提供桌面 GUI 和命令行 CLI，支持网页图片扫描、图片过滤、异步下载、分类存储、Hash 去重、报告输出、本地图片拼接、画布适配、文字水印和 Windows 桌面壁纸设置。

## 功能特性

- 桌面 GUI：扫描整理、壁纸库、图片合成、图片水印。
- CLI 子命令：`gui`、`scan`、`merge`、`watermark`。
- 网页解析：提取 `img`、`source`、`a` 标签中的图片链接。
- 扫描深度：支持只扫当前页，也支持继续扫描页面链接。
- 域名控制：同站、任意域名、白名单域名、黑名单域名。
- 请求配置：User-Agent、Referer、Cookie、超时、重试、代理。
- 图片过滤：宽高、文件大小、格式、横屏、URL 关键词。
- 图片格式：`jpg`、`jpeg`、`png`、`webp`、`avif`、`gif`。
- 存储整理：按站点、分辨率、日期和格式分类保存。
- 去重能力：SHA-256 Hash 和感知 Hash 去重。
- 报告输出：同时生成 Markdown 和 JSON 报告。
- 图片处理：自动布局、横向拼接、九宫格、自定义画布、模糊背景、Logo 水印、文字水印。

## 技术栈

| 依赖 | 用途 |
| --- | --- |
| `clap` | CLI 参数解析 |
| `tokio` | 异步运行时 |
| `reqwest` | HTTP 请求、Cookie、压缩、代理 |
| `scraper` | HTML 解析 |
| `image` | 图片读取、保存和格式识别 |
| `imageproc` | 图片绘制和水印处理 |
| `ab_glyph` | 字体渲染 |
| `serde` / `serde_json` | 配置、报告和去重索引序列化 |
| `sha2` | SHA-256 Hash |
| `eframe` / `egui` | 桌面 GUI |
| `rfd` | GUI 文件选择框 |
| `windows-sys` | Windows 桌面壁纸设置 |

## 目录结构

```text
.
├── Cargo.toml
├── Cargo.lock
├── README.md
├── PROJECT_DOCUMENTATION.md
├── rust_wallpaper_studio_requirements.md
├── src
│   ├── main.rs
│   ├── cli.rs
│   ├── config.rs
│   ├── scanner.rs
│   ├── downloader.rs
│   ├── filter.rs
│   ├── storage.rs
│   ├── image_processor.rs
│   ├── desktop.rs
│   ├── report.rs
│   └── app.rs
└── dist
    ├── wallpaper_studio.exe
    ├── reports
    └── wallpapers
```

## 环境要求

需要安装 Rust 工具链：

```powershell
rustc --version
cargo --version
```

如果没有安装 Rust，可以通过 Rustup 安装：

```powershell
winget install Rustlang.Rustup
```

进入项目目录：

```powershell
cd D:\prioject\agent_dome\rest_agent
```

项目内 `.cargo/config.toml` 默认配置了 Windows GNU 构建目标：

```toml
[target.x86_64-pc-windows-gnu]
linker = "rust-lld"

[build]
target = "x86_64-pc-windows-gnu"
```

## 快速开始

### 启动 GUI

开发模式：

```powershell
cargo run
```

或：

```powershell
cargo run -- gui
```

运行已打包程序：

```powershell
.\dist\wallpaper_studio.exe
```

或：

```powershell
.\dist\wallpaper_studio.exe gui
```

### 扫描网页图片

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers
```

### 合成图片

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o merged.jpg --mode horizontal
```

### 添加水印

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料"
```

## GUI 使用

GUI 包含四个页面：

| 页面 | 说明 |
| --- | --- |
| 扫描整理 | 输入网站 URL、输出目录、分辨率、扫描深度、并发数、域名规则、关键词过滤和请求头配置 |
| 壁纸库 | 查看本地图片列表，扫描输出目录，选择图片并设置为桌面壁纸 |
| 图片合成 | 生成自动布局、横向拼接、九宫格或自定义画布壁纸 |
| 图片水印 | 给单张图片添加平铺文字水印 |

## CLI 使用

查看总帮助：

```powershell
.\dist\wallpaper_studio.exe --help
```

可用子命令：

```text
gui
scan
merge
watermark
help
```

### `gui`

启动桌面 GUI。

```powershell
.\dist\wallpaper_studio.exe gui
```

不传子命令时也会启动 GUI：

```powershell
.\dist\wallpaper_studio.exe
```

### `scan`

扫描网页或图片 URL，过滤并保存图片。

```powershell
.\dist\wallpaper_studio.exe scan [OPTIONS] <URL>
```

常用示例：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --min-width 1920 --min-height 1080
```

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --depth 1 --concurrency 16
```

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --domain-mode any
```

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --include-keyword wallpaper,4k --exclude-keyword avatar,icon,thumbnail,logo
```

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --report reports\audit.md
```

`scan` 参数：

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `<URL>` | 必填 | 起始网页 URL 或图片 URL |
| `-o, --output <OUTPUT>` | `wallpapers` | 图片输出目录 |
| `--min-width <MIN_WIDTH>` | `1920` | 最小宽度 |
| `--min-height <MIN_HEIGHT>` | `1080` | 最小高度 |
| `--max-width <MAX_WIDTH>` | 无 | 最大宽度 |
| `--max-height <MAX_HEIGHT>` | 无 | 最大高度 |
| `--min-bytes <MIN_BYTES>` | `0` | 最小文件大小，单位字节 |
| `--max-bytes <MAX_BYTES>` | 无 | 最大文件大小，单位字节 |
| `--depth <DEPTH>` | `0` | 页面扫描深度 |
| `--concurrency <CONCURRENCY>` | `8` | 并发下载数量 |
| `--timeout-secs <TIMEOUT_SECS>` | `20` | 请求超时秒数 |
| `--retries <RETRIES>` | `2` | 下载失败重试次数 |
| `--domain-mode <DOMAIN_MODE>` | `same-site` | 域名模式：`same-site`、`any`、`allow-list` |
| `--allow-domain <ALLOW_DOMAIN>` | 无 | 允许域名，多个值用英文逗号分隔 |
| `--block-domain <BLOCK_DOMAIN>` | 无 | 屏蔽域名，多个值用英文逗号分隔 |
| `--include-keyword <INCLUDE_KEYWORD>` | 无 | URL 必须包含的关键词，多个值用英文逗号分隔 |
| `--exclude-keyword <EXCLUDE_KEYWORD>` | 无 | URL 需要排除的关键词，多个值用英文逗号分隔 |
| `--format <FORMAT>` | `jpg,jpeg,png,webp,avif,gif` | 允许图片格式，多个值用英文逗号分隔 |
| `--landscape <LANDSCAPE>` | `true` | 是否只接受横屏图片，可传 `true` 或 `false` |
| `--classify` | `true` | 是否分类存储 |
| `--dedupe` | `true` | 是否启用去重 |
| `--naming <NAMING>` | `{site}_{width}x{height}_{timestamp}_{hash}` | 文件命名模板 |
| `--user-agent <USER_AGENT>` | 无 | 自定义 User-Agent |
| `--referer <REFERER>` | 无 | 自定义 Referer |
| `--cookie <COOKIE>` | 无 | 自定义 Cookie |
| `--proxy <PROXY>` | 无 | HTTP/HTTPS 代理 |
| `--report <REPORT>` | 无 | Markdown 报告输出路径 |

命名模板支持：

| 变量 | 说明 |
| --- | --- |
| `{site}` | 起始 URL 的站点域名 |
| `{width}` | 图片宽度 |
| `{height}` | 图片高度 |
| `{timestamp}` | 保存时间，格式为 `yyyyMMddHHmmss` |
| `{hash}` | 图片 SHA-256 前 12 位 |

### `merge`

将多张本地图片合成为一张图片。

```powershell
.\dist\wallpaper_studio.exe merge [OPTIONS] [IMAGES]...
```

常用示例：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o auto.jpg --mode auto --width 3840 --height 2160
```

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o merged.jpg --mode horizontal
```

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg img4.jpg img5.jpg img6.jpg img7.jpg img8.jpg img9.jpg -o grid.jpg --mode grid
```

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg -o canvas_4k.jpg --mode canvas --width 3840 --height 2160 --blur-background
```

`merge` 参数：

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `[IMAGES]...` | 无 | 输入图片列表 |
| `-o, --output <OUTPUT>` | `merged.jpg` | 输出文件 |
| `--mode <MODE>` | `auto` | 合成模式：`auto`、`horizontal`、`grid`、`canvas` |
| `--width <WIDTH>` | `3840` | 画布宽度 |
| `--height <HEIGHT>` | `2160` | 画布高度 |
| `--background <BACKGROUND>` | `#111111` | 背景色 |
| `--blur-background` | `false` | 使用模糊背景 |
| `--watermark <WATERMARK>` | 无 | 添加右下角文字水印 |
| `--logo <LOGO>` | 无 | 添加右上角 Logo |

### `watermark`

给单张图片添加平铺文字水印。

```powershell
.\dist\wallpaper_studio.exe watermark [OPTIONS] --output <OUTPUT> --text <TEXT> <IMAGE>
```

常用示例：

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料"
```

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料" --opacity 0.45 --font-size 36
```

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料" --color "#AA0000" --spacing-x 320 --spacing-y 220 --angle -35
```

`watermark` 参数：

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `<IMAGE>` | 必填 | 输入图片 |
| `-o, --output <OUTPUT>` | 必填 | 输出图片 |
| `-t, --text <TEXT>` | 必填 | 水印文字 |
| `--opacity <OPACITY>` | `0.65` | 水印透明度 |
| `--font-size <FONT_SIZE>` | `42` | 字体大小 |
| `--color <COLOR>` | `#666666` | 字体颜色 |
| `--spacing-x <SPACING_X>` | `260` | 横向间距 |
| `--spacing-y <SPACING_Y>` | `180` | 纵向间距 |
| `--angle <ANGLE>` | `-28` | 倾斜角度 |

## 输出规则

启用分类存储时，图片保存路径格式为：

```text
<output>\<site>\<width>x<height>\<yyyy-MM-dd>\<format>\<filename>.<format>
```

示例：

```text
D:\wallpapers\example_com\3840x2160\2026-05-14\jpg\example_com_3840x2160_20260514123000_a1b2c3d4e5f6.jpg
```

去重索引文件：

```text
<output>\.wallpaper_hashes.json
```

报告文件：

```text
reports\audit.md
reports\audit.json
```

## 编译

Debug 编译：

```powershell
cargo build
```

Release 编译：

```powershell
cargo build --release
```

默认输出路径：

```text
target\x86_64-pc-windows-gnu\release\wallpaper_studio.exe
```

如果没有使用项目内 `.cargo/config.toml` 的默认 target，也可能输出到：

```text
target\release\wallpaper_studio.exe
```

## 打包

最小打包：

```powershell
cd D:\prioject\agent_dome\rest_agent
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item target\x86_64-pc-windows-gnu\release\wallpaper_studio.exe dist\wallpaper_studio.exe -Force
```

如果输出在 `target\release`：

```powershell
Copy-Item target\release\wallpaper_studio.exe dist\wallpaper_studio.exe -Force
```

创建默认输出目录：

```powershell
New-Item -ItemType Directory -Force -Path dist\wallpapers | Out-Null
New-Item -ItemType Directory -Force -Path dist\reports | Out-Null
```

压缩发布包：

```powershell
Compress-Archive -Path dist\* -DestinationPath wallpaper_studio_windows_x64.zip -Force
```

发布包最小内容：

```text
dist\wallpaper_studio.exe
```

打包检查：

- `cargo build --release` 能成功完成。
- `dist\wallpaper_studio.exe --help` 能正常输出帮助。
- `dist\wallpaper_studio.exe gui` 能打开 GUI。
- `dist\wallpaper_studio.exe watermark input.jpg -o output.jpg -t test` 能生成图片。

## 开发命令

格式化代码：

```powershell
cargo fmt
```

静态检查：

```powershell
cargo clippy
```

查看帮助：

```powershell
cargo run -- --help
cargo run -- scan --help
cargo run -- merge --help
cargo run -- watermark --help
```

## 注意事项

- 当前爬虫解析 HTML 静态内容，不执行 JavaScript。
- `--depth` 越大，扫描页面越多，建议从 `0` 或 `1` 开始。
- `--concurrency` 过高可能触发目标站限流。
- 部分网站需要设置 `--user-agent`、`--referer` 或 `--cookie` 才能下载原图。
- `--domain-mode any` 会扩大下载范围，适合图片托管在 CDN 的站点。
- 水印文字需要系统可用字体。程序会优先尝试 Windows 字体：`simhei.ttf`、`msyh.ttc`、`simsun.ttc`、`arial.ttf`。
- Windows 设置桌面壁纸功能依赖系统 API，其他平台可能不可用或行为不同。

## FAQ

### 为什么没有下载到图片？

可能原因：

- 页面中的图片是 JS 动态渲染，HTML 中没有直接图片链接。
- 图片尺寸低于 `--min-width` / `--min-height`。
- 默认 `--landscape true` 过滤掉了竖图。
- 图片格式不在 `--format` 列表中。
- 图片在 CDN 域名上，需要配置 `--allow-domain` 或 `--domain-mode any`。
- 目标站需要 `User-Agent`、`Referer` 或 `Cookie`。

可以尝试：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o wallpapers --domain-mode any --landscape false --min-width 0 --min-height 0 --user-agent "Mozilla/5.0"
```

### 如何关闭横屏过滤？

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o wallpapers --landscape false
```

### 如何避免重复下载？

保持默认 `--dedupe` 即可。程序会在输出目录下维护：

```text
.wallpaper_hashes.json
```

### 如何生成 4K 壁纸画布？

```powershell
.\dist\wallpaper_studio.exe merge input.jpg -o output_4k.jpg --mode canvas --width 3840 --height 2160 --blur-background
```

## 详细文档

更完整的项目说明见：

[PROJECT_DOCUMENTATION.md](./PROJECT_DOCUMENTATION.md)
