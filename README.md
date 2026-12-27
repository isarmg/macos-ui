# macos-ui (GPUI + `gpui-base` Apple HIG Desktop UI Architecture)

一套“**视觉语法统一对标 Apple HIG（macOS 设计语言），系统交互严格遵守当前 OS 规范**”的跨平台桌面应用控件体系与 Rust 工程骨架，基于独立 `gpui` (`0.3.0`) 与无样式交互底座 `gpui-base` (`1.1.0`)。

- **阶段一（当前）**：Windows 11（22H2+ 原生 DWM Mica / Mica Alt / Acrylic、自定义透明标题栏 + 右上角窗口控制区 + 原生 Snap Layouts、100%/125%/150% DPI 物理 1px 发丝线、全平台统一 Apple 字体栈 `SF Pro Text` / `SF Pro Display` / `PingFang SC` / `SF Mono` 与中文 IME 候选框定位）。
- **阶段二**：平滑扩展至 macOS（Vibrancy、左上交通灯安全区、原生顶部菜单栏，`ui-kit` 零改动）。
- **未来**：通过 `ui-platform` 演进至 Linux / Web（同样共享统一的 Apple 字体栈与 `assets/fonts/` 自动加载机制）。

## 三层解耦架构

```text
/sarmg/macos-ui
├── crates/
│   ├── app-core/       # 业务逻辑内核层（纯 Rust，零 gpui 依赖）
│   ├── ui-platform/    # 隔离的平台适配层（全仓库唯一允许 #[cfg(target_os)]）
│   ├── ui-theme/       # 语义化 Design Tokens（Light/Dark × Active/Inactive × L0/L1/L2 + 物理像素对齐）
│   └── ui-kit/         # Apple HIG 审美组件库（基于 gpui-base，零 #[cfg(target_os)]）
└── apps/
    ├── gallery/        # 单页 Component Gallery 验收工作台
    └── desktop/        # 正式业务应用壳骨架
```

## 快速运行与验证

### 1. 在 Windows 11 上运行 Component Gallery 验收工作台
```powershell
cargo run -p gallery
```

### 2. 运行正式桌面应用壳骨架
```powershell
cargo run -p desktop
```

### 3. 运行单元测试与架构检查
```bash
cargo test --workspace
cargo check --workspace
```

在已安装字体和 GPUI 依赖的 Linux 环境中，可单独运行 Gallery 的鼠标和键盘交互测试。

```bash
GPUI_HEADLESS=1 cargo test -p gallery headless_gallery -- --ignored
```
