# Wallpaper Studio 项目完整文档

## 1. 项目介绍

`wallpaper_studio` 是一个纯 Rust 实现的壁纸扫描、下载、整理和图片处理工具。项目同时提供桌面 GUI 和命令行 CLI 两种使用方式，适合用于从网页扫描高清壁纸、本地壁纸整理、图片拼接、画布适配、文字水印和桌面壁纸设置。

项目当前包名为 `wallpaper_studio`，版本为 `0.1.0`，主程序入口位于 `src/main.rs`，CLI 定义位于 `src/cli.rs`。

核心能力：

- 网页图片链接解析：支持 `img`、`source`、`a` 标签中的图片 URL。
- 扫描深度控制：支持只扫描当前页面，也支持继续扫描页面中的链接。
- 域名策略：支持同站、任意域名、白名单域名和黑名单域名。
- 下载控制：支持并发数、超时、重试、代理、自定义请求头。
- 图片过滤：支持宽高、文件大小、格式、横屏过滤、URL 关键词过滤。
- 存储整理：支持按站点、分辨率、日期和格式分类保存。
- 去重：支持 SHA-256 Hash 和感知 Hash 去重。
- 报告输出：支持 Markdown 报告和 JSON 报告。
- 图片处理：支持自动布局、横向拼接、九宫格、自定义画布、模糊背景、Logo 水印、文字水印。
- 桌面 GUI：支持扫描整理、壁纸库、图片合成、图片水印和 Windows 桌面壁纸设置。

## 2. 技术栈

项目使用 Rust 2021 Edition，主要依赖如下：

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
| `chrono` | 时间戳与日期目录 |
| `eframe` / `egui` | 桌面 GUI |
| `rfd` | GUI 文件选择框 |
| `windows-sys` | Windows 桌面壁纸设置 |

## 3. 项目目录结构

```text
D:\prioject\agent_dome\rest_agent
  Cargo.toml
  Cargo.lock
  README.md
  PROJECT_DOCUMENTATION.md
  rust_wallpaper_studio_requirements.md
  src/
    main.rs
    cli.rs
    config.rs
    scanner.rs
    downloader.rs
    filter.rs
    storage.rs
    image_processor.rs
    desktop.rs
    report.rs
    app.rs
  dist/
    wallpaper_studio.exe
    reports/
    wallpapers/
```

主要源码说明：

| 文件 | 说明 |
| --- | --- |
| `src/main.rs` | 程序入口，启动 Tokio 运行时并执行 CLI |
| `src/cli.rs` | CLI 子命令和参数定义 |
| `src/app.rs` | 桌面 GUI 应用 |
| `src/config.rs` | 扫描、请求、存储、合成配置结构 |
| `src/scanner.rs` | 网页扫描、链接提取、下载调度 |
| `src/downloader.rs` | HTTP Client 构建和请求执行 |
| `src/filter.rs` | 图片格式、尺寸、大小、关键词等过滤 |
| `src/storage.rs` | 文件保存、分类目录、命名模板、去重索引 |
| `src/image_processor.rs` | 图片拼接、画布适配、水印处理 |
| `src/desktop.rs` | 桌面壁纸设置 |
| `src/report.rs` | Markdown 和 JSON 报告输出 |

## 4. 环境要求

需要 Windows 环境和 Rust 工具链。

检查 Rust 是否可用：

```powershell
rustc --version
cargo --version
```

如果没有安装 Rust，可以通过 Rustup 安装：

```powershell
winget install Rustlang.Rustup
```

安装完成后重新打开 PowerShell，然后进入项目目录：

```powershell
cd D:\prioject\agent_dome\rest_agent
```

项目内已经存在 `.cargo/config.toml`，默认构建目标为：

```text
x86_64-pc-windows-gnu
```

并配置了：

```toml
[target.x86_64-pc-windows-gnu]
linker = "rust-lld"

[build]
target = "x86_64-pc-windows-gnu"
```

## 5. 快速开始

### 5.1 启动 GUI

默认运行程序会打开 GUI：

```powershell
cargo run
```

也可以显式启动：

```powershell
cargo run -- gui
```

如果使用已经打包好的程序：

```powershell
.\dist\wallpaper_studio.exe
```

或：

```powershell
.\dist\wallpaper_studio.exe gui
```

### 5.2 扫描一个网页

开发模式：

```powershell
cargo run -- scan https://example.com -o D:\wallpapers
```

Release 程序：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers
```

### 5.3 合成图片

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o merged.jpg --mode horizontal
```

### 5.4 给图片添加水印

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "My Wallpaper"
```

## 6. GUI 使用方式

GUI 包含四个主要页面。

### 6.1 扫描整理

用于输入目标 URL、输出目录、分辨率过滤、扫描深度、并发下载数、域名规则、关键词过滤和请求头配置。

常用字段：

| 字段 | 说明 |
| --- | --- |
| 目标 URL | 要扫描的网页地址或图片地址 |
| 输出目录 | 图片保存目录，默认 `wallpapers` |
| 最低宽 / 最低高 | 图片最小分辨率，默认 `1920x1080` |
| 扫描深度 | `0` 只扫当前页，`1` 继续扫当前页链接出去的一层页面 |
| 并发下载 | 同时下载图片数量，默认 `8` |
| 横屏优先 | 开启后只接受宽度大于等于高度的图片 |
| 自动分类存储 | 按站点、分辨率、日期、格式创建目录 |
| Hash 去重 | 避免重复保存相同或近似图片 |
| 域名规则 | 同站、任意域名或白名单 |
| 允许域名 | 允许额外 CDN 或图片域名 |
| 屏蔽域名 | 屏蔽指定域名 |
| 包含关键词 | URL 中必须包含的关键词 |
| 排除关键词 | URL 中不能包含的关键词 |
| 图片格式 | 允许的图片格式，默认 `jpg,jpeg,png,webp,avif,gif` |
| User-Agent / Referer / Cookie / Proxy | 请求配置 |
| 报告路径 | 生成 Markdown 和 JSON 报告的位置 |

### 6.2 壁纸库

用于管理已下载或手动添加的图片。

支持：

- 手动添加图片路径。
- 扫描当前输出目录中的图片。
- 选择图片。
- Windows 下将选中图片设置为桌面壁纸。

### 6.3 图片合成

用于把多张本地图片合成为一张壁纸。

支持模式：

| 模式 | 说明 |
| --- | --- |
| 自动布局 | 根据图片数量和目标画布比例自动选择布局 |
| 横向拼接 | 将多张图片等高横向拼接 |
| 九宫格 | 使用 3 列网格，单格尺寸为 `640x360` |
| 自定义画布 | 将第一张图适配到指定画布，可使用模糊背景 |

可选能力：

- 设置画布宽高。
- 设置背景色。
- 使用模糊背景。
- 添加文字水印。
- 添加 Logo 水印。

### 6.4 图片水印

用于给单张图片添加平铺文字水印。

支持：

- 水印文字。
- 透明度。
- 字体大小。
- 字体颜色。
- 横向间距。
- 纵向间距。
- 倾斜角度。
- 输出 jpg、png、webp 等图片格式。

## 7. CLI 使用方式

查看总帮助：

```powershell
.\dist\wallpaper_studio.exe --help
```

输出的子命令：

```text
gui
scan
merge
watermark
help
```

### 7.1 `gui`

启动桌面 GUI。

```powershell
.\dist\wallpaper_studio.exe gui
```

不传子命令时也会启动 GUI：

```powershell
.\dist\wallpaper_studio.exe
```

### 7.2 `scan`

扫描网页或图片 URL，过滤并保存图片。

命令格式：

```powershell
.\dist\wallpaper_studio.exe scan [OPTIONS] <URL>
```

示例：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --min-width 1920 --min-height 1080
```

#### `scan` 参数表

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
| `-h, --help` | 无 | 查看帮助 |

#### `scan` 常用示例

只扫描当前页：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --depth 0
```

扫描当前页并继续扫描一层链接：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --depth 1
```

下载 4K 及以上图片：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --min-width 3840 --min-height 2160
```

允许 CDN 图片域名：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --domain-mode same-site --allow-domain cdn.example.com
```

允许任意域名图片：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --domain-mode any
```

只允许白名单域名：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --domain-mode allow-list --allow-domain example.com,images.examplecdn.com
```

关键词过滤：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --include-keyword wallpaper,4k --exclude-keyword avatar,icon,thumbnail,logo
```

指定图片格式：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --format jpg,png,webp
```

包含请求头、超时、重试和代理：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --user-agent "Mozilla/5.0" --referer https://example.com --timeout-secs 30 --retries 3 --proxy http://127.0.0.1:7890
```

输出报告：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --report reports\audit.md
```

程序会同时生成：

```text
reports\audit.md
reports\audit.json
```

自定义命名模板：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o D:\wallpapers --naming "{site}_{width}x{height}_{timestamp}_{hash}"
```

支持的命名变量：

| 变量 | 说明 |
| --- | --- |
| `{site}` | 起始 URL 的站点域名 |
| `{width}` | 图片宽度 |
| `{height}` | 图片高度 |
| `{timestamp}` | 保存时间，格式为 `yyyyMMddHHmmss` |
| `{hash}` | 图片 SHA-256 前 12 位 |

### 7.3 `merge`

将多张本地图片合成为一张图片。

命令格式：

```powershell
.\dist\wallpaper_studio.exe merge [OPTIONS] [IMAGES]...
```

#### `merge` 参数表

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `[IMAGES]...` | 无 | 输入图片列表 |
| `-o, --output <OUTPUT>` | `merged.jpg` | 输出文件 |
| `--mode <MODE>` | `auto` | 合成模式：`auto`、`horizontal`、`grid`、`canvas` |
| `--width <WIDTH>` | 视模式而定，默认画布 `3840` | 画布宽度 |
| `--height <HEIGHT>` | 视模式而定，默认画布 `2160` | 画布高度 |
| `--background <BACKGROUND>` | `#111111` | 背景色，十六进制格式 |
| `--blur-background` | `false` | 是否使用模糊背景 |
| `--watermark <WATERMARK>` | 无 | 添加右下角文字水印 |
| `--logo <LOGO>` | 无 | 添加右上角 Logo |
| `-h, --help` | 无 | 查看帮助 |

#### `merge` 常用示例

自动布局：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o auto.jpg --mode auto --width 3840 --height 2160
```

横向拼接：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg -o merged.jpg --mode horizontal
```

九宫格：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg img2.jpg img3.jpg img4.jpg img5.jpg img6.jpg img7.jpg img8.jpg img9.jpg -o grid.jpg --mode grid
```

自定义 4K 画布：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg -o canvas_4k.jpg --mode canvas --width 3840 --height 2160 --background "#202020"
```

使用模糊背景适配画布：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg -o canvas_blur.jpg --mode canvas --width 3840 --height 2160 --blur-background
```

添加文字水印：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg -o watermarked_canvas.jpg --mode canvas --width 1920 --height 1080 --watermark "My Wallpaper"
```

添加 Logo：

```powershell
.\dist\wallpaper_studio.exe merge img1.jpg -o logo_canvas.jpg --mode canvas --width 1920 --height 1080 --logo logo.png
```

### 7.4 `watermark`

给单张图片添加平铺文字水印。

命令格式：

```powershell
.\dist\wallpaper_studio.exe watermark [OPTIONS] --output <OUTPUT> --text <TEXT> <IMAGE>
```

#### `watermark` 参数表

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `<IMAGE>` | 必填 | 输入图片 |
| `-o, --output <OUTPUT>` | 必填 | 输出图片 |
| `-t, --text <TEXT>` | 必填 | 水印文字 |
| `--opacity <OPACITY>` | `0.65` | 水印透明度，范围建议 `0.0` 到 `1.0` |
| `--font-size <FONT_SIZE>` | `42` | 字体大小 |
| `--color <COLOR>` | `#666666` | 字体颜色 |
| `--spacing-x <SPACING_X>` | `260` | 横向间距 |
| `--spacing-y <SPACING_Y>` | `180` | 纵向间距 |
| `--angle <ANGLE>` | `-28` | 倾斜角度 |
| `-h, --help` | 无 | 查看帮助 |

#### `watermark` 常用示例

基础水印：

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料"
```

调整透明度和字体大小：

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料" --opacity 0.45 --font-size 36
```

调整颜色、间距和角度：

```powershell
.\dist\wallpaper_studio.exe watermark input.jpg -o watermarked.jpg -t "内部资料" --color "#AA0000" --spacing-x 320 --spacing-y 220 --angle -35
```

## 8. 输出目录和文件规则

当 `--classify` 启用时，图片保存路径格式为：

```text
<output>\<site>\<width>x<height>\<yyyy-MM-dd>\<format>\<filename>.<format>
```

示例：

```text
D:\wallpapers\example_com\3840x2160\2026-05-14\jpg\example_com_3840x2160_20260514123000_a1b2c3d4e5f6.jpg
```

去重索引文件保存在输出目录下：

```text
<output>\.wallpaper_hashes.json
```

报告输出：

```text
reports\audit.md
reports\audit.json
```

Markdown 报告包含：

- 起始 URL。
- 扫描页面数量。
- 发现图片候选数量。
- 保存数量。
- 跳过数量。
- 最小分辨率。
- 输出目录。
- 已保存图片列表。

JSON 报告包含结构化的 `ScanSummary` 数据，方便后续程序读取。

## 9. 编译方式

### 9.1 Debug 编译

```powershell
cd D:\prioject\agent_dome\rest_agent
cargo build
```

输出路径：

```text
target\x86_64-pc-windows-gnu\debug\wallpaper_studio.exe
```

### 9.2 Release 编译

```powershell
cd D:\prioject\agent_dome\rest_agent
cargo build --release
```

输出路径：

```text
target\x86_64-pc-windows-gnu\release\wallpaper_studio.exe
```

如果你的 Cargo 没有使用项目内 `.cargo/config.toml` 的默认 target，也可能输出到：

```text
target\release\wallpaper_studio.exe
```

### 9.3 使用本项目内置 Rustup 环境构建

当前项目目录中存在 `.rustup` 和 `.cargo` 目录。如果需要强制使用项目内的 Rustup/Cargo 环境，可以在 PowerShell 中设置环境变量后构建：

```powershell
cd D:\prioject\agent_dome\rest_agent
$env:RUSTUP_HOME = Join-Path (Get-Location) ".rustup"
$env:CARGO_HOME = Join-Path (Get-Location) ".cargo"
.\.cargo\bin\cargo.exe build --release
```

## 10. 打包方式

### 10.1 最小打包

Release 编译完成后，创建或更新 `dist` 目录：

```powershell
cd D:\prioject\agent_dome\rest_agent
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item target\x86_64-pc-windows-gnu\release\wallpaper_studio.exe dist\wallpaper_studio.exe -Force
```

如果你的输出在 `target\release`：

```powershell
Copy-Item target\release\wallpaper_studio.exe dist\wallpaper_studio.exe -Force
```

最小发布包只需要：

```text
dist\wallpaper_studio.exe
```

### 10.2 带示例目录的打包

可以保留以下目录，方便首次运行时查看产物结构：

```text
dist\
  wallpaper_studio.exe
  wallpapers\
  reports\
```

创建目录：

```powershell
cd D:\prioject\agent_dome\rest_agent
New-Item -ItemType Directory -Force -Path dist\wallpapers | Out-Null
New-Item -ItemType Directory -Force -Path dist\reports | Out-Null
```

### 10.3 压缩发布包

```powershell
cd D:\prioject\agent_dome\rest_agent
Compress-Archive -Path dist\* -DestinationPath wallpaper_studio_windows_x64.zip -Force
```

发布给其他 Windows 机器时，解压后运行：

```powershell
.\wallpaper_studio.exe
```

或使用 CLI：

```powershell
.\wallpaper_studio.exe scan https://example.com -o wallpapers
```

### 10.4 打包检查清单

打包前建议检查：

- `cargo build --release` 是否成功。
- `dist\wallpaper_studio.exe --help` 是否能正常输出帮助。
- `dist\wallpaper_studio.exe gui` 是否能打开 GUI。
- `dist\wallpaper_studio.exe watermark input.jpg -o output.jpg -t test` 是否能生成图片。
- 如果要发布给无 Rust 环境的用户，确认发布包中包含的是 release exe，而不是源码目录。

## 11. 开发常用命令

格式化代码：

```powershell
cargo fmt
```

静态检查：

```powershell
cargo clippy
```

Debug 运行 GUI：

```powershell
cargo run
```

Debug 运行 CLI：

```powershell
cargo run -- scan https://example.com -o wallpapers
```

Release 构建：

```powershell
cargo build --release
```

查看 CLI 帮助：

```powershell
cargo run -- --help
cargo run -- scan --help
cargo run -- merge --help
cargo run -- watermark --help
```

## 12. 使用注意事项

- 当前爬虫解析 HTML 静态内容，不执行 JavaScript。如果图片链接需要浏览器 JS 渲染后才出现，CLI 可能无法抓取。
- `--depth` 越大，扫描页面越多，请谨慎设置，建议从 `0` 或 `1` 开始。
- `--concurrency` 过高可能触发目标站限流，也可能占用更多本机网络和内存。
- 部分网站需要设置 `--user-agent`、`--referer` 或 `--cookie` 才能下载原图。
- `--domain-mode any` 会允许任意外链图片，适合图片托管在 CDN 的站点，但也会扩大下载范围。
- `--classify` 和 `--dedupe` 当前默认启用。
- 水印文字需要系统可用字体。程序会优先尝试 Windows 字体：`simhei.ttf`、`msyh.ttc`、`simsun.ttc`、`arial.ttf`。
- Windows 设置桌面壁纸功能依赖系统 API，其他平台可能不可用或行为不同。

## 13. 常见问题

### 13.1 为什么没有下载到图片？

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

### 13.2 如何只下载竖图或不过滤方向？

当前 CLI 提供的是横屏过滤开关。关闭横屏过滤：

```powershell
.\dist\wallpaper_studio.exe scan https://example.com -o wallpapers --landscape false
```

### 13.3 如何避免重复下载？

保持默认 `--dedupe` 即可。程序会在输出目录下维护：

```text
.wallpaper_hashes.json
```

如果删除该文件，后续运行将重新建立去重索引。

### 13.4 如何生成 4K 壁纸画布？

```powershell
.\dist\wallpaper_studio.exe merge input.jpg -o output_4k.jpg --mode canvas --width 3840 --height 2160 --blur-background
```

### 13.5 如何查看所有参数？

```powershell
.\dist\wallpaper_studio.exe --help
.\dist\wallpaper_studio.exe scan --help
.\dist\wallpaper_studio.exe merge --help
.\dist\wallpaper_studio.exe watermark --help
```

## 14. 当前已存在的发布产物

当前项目目录中已经存在：

```text
dist\wallpaper_studio.exe
```

该文件可以直接运行。当前 `dist` 目录中还包含测试生成的图片和报告目录，正式发布时可以只保留 `wallpaper_studio.exe`，也可以保留 `wallpapers` 和 `reports` 作为默认输出目录。
