# Apple Unified Fonts (`assets/fonts/`)

本工程在 **Windows 11 / macOS / Linux** 全平台统一使用 Apple HIG 官方字体族：

- 正文与控件（`< 20pt`）：`SF Pro Text` + `PingFang SC`
- 大标题（`≥ 20pt`）：`SF Pro Display` + `PingFang SC`
- 等宽数字与代码：`SF Mono`

## 在 Windows 11 / Linux 上启用原生 Apple 字体

`ui_kit::init(cx)` 启动时会自动扫描可执行文件同级或工作目录下的 `assets/fonts/` 目录，将全部 `.otf` / `.ttf` / `.ttc` 注册到 GPUI `TextSystem`（无需系统级安装）：

1. 从 [Apple Developer Fonts](https://developer.apple.com/fonts/) 下载官方 **SF Pro** 与 **SF Mono**（以及 macOS 系统的 `PingFang.ttc` / 苹方-简）。
2. 将字体文件复制到本目录（例如 `SF-Pro-Text-Regular.otf`、`SF-Pro-Text-Medium.otf`、`SF-Pro-Text-Semibold.otf`、`SF-Pro-Display-Bold.otf`、`SF-Mono-Regular.otf`、`PingFang.ttc`）。
3. 直接运行 `cargo run -p gallery` 或 `cargo run -p desktop` 即可生效；如需打包为单文件 `.exe`，可改用 `ui_kit::init_with_fonts(cx, vec![Cow::Borrowed(include_bytes!(...))])`。
