# macos-ui (GPUI + `gpui-base` Apple HIG Desktop UI Architecture)

一套“**视觉语法统一对标 Apple HIG（macOS 设计语言），系统交互严格遵守当前 OS 规范**”的跨平台桌面应用控件体系与 Rust 工程骨架，基于独立 `gpui` (`0.3.0`) 与无样式交互底座 `gpui-base` (`1.1.0`)。

## 视觉设计与平台边界

- macOS、Windows 11、Linux 共享 GPUI 控件、连续圆角、语义颜色、间距、字体配置与交互状态；外观不依赖 OS 原生控件。
- 以更清晰的层级、克制的玻璃效果、亮暗主题及统一的强调色实现独立视觉风格。所有强调色填充/悬停/按下的白色前景采用 4.5:1 对比度底线，辅助文字与失焦状态仍应清晰。
- 默认内嵌 Open Sans（正文/标题）与 Noto Sans Mono（等宽数字），统一 Latin 字形和字重，使用开源许可证；中文首选 Noto Sans CJK SC（按需安装或合法提供），再回退到各系统字体。详见 [字体说明](assets/fonts/README.md)。
- 默认背景由 GPUI 绘制同一套低饱和渐变，内层保留半透明面板和高光，不透出用户桌面；平台的 Mica/Vibrancy/Acrylic 可在样例中选择，Linux 不支持时安全回退。
- 窗口管理保留各平台原生习惯：Windows Snap Layouts、macOS 交通灯与原生菜单、Linux 不透明回退。系统合成器、系统字体安装与抗锯齿差异不能保证逐像素一致。
- 跨平台检查由 CI 验证编译和单元测试；真正的桌面截图与交互验收仍需各 OS 实机测试，不将编译成功等同视觉一致。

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
    ├── desktop/        # 正式业务应用壳骨架
    └── demo/           # Focus Desk 可交互样例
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

### 3. 运行 Focus Desk 样例
```bash
cargo run -p demo
```

### 4. 运行单元测试与架构检查
```bash
cargo test --workspace
cargo check --workspace
```

在已安装字体和 GPUI 依赖的 Linux 环境中，可单独运行 Gallery 的鼠标和键盘交互测试。

```bash
GPUI_HEADLESS=1 cargo test -p gallery headless_gallery -- --ignored
```

### 5. 真实窗口视觉回归

```bash
cargo run -p gallery -- --appearance=light
cargo run -p demo -- --appearance=dark
```

两种启动参数仅设定初始主题，窗口内仍可切换。省略参数继续跟随系统。GitHub Actions 在 Linux X11 真实启动 Gallery / Focus Desk，捕获浅色 100%、深色 150%、紧凑窗口以及删除确认弹窗；以实际物理像素比例核验高 DPI，而不缩放截图。macOS / Windows runner 也尝试捕获可见的原生应用窗口，若没有可用桌面或录屏权限则明确报告，不把空白图视作成功。

### 6. 日常输入与菜单交互

自绘菜单需要使用 `Popover::track_focus` 和 `MenuList::keyboard_navigation` 传入同一个焦点句柄；支持 Up/Down 循环、Home/End、Enter/Space，以及 Escape 关闭后恢复焦点。菜单项通过底层可访问按钮公开角色与标签，跳过禁用项及分隔线。菜单使用不透文字的 L2 表面并保留高光和阴影；普通 Popover 仍使用半透明材质。文本输入清除按钮预留固定空间，点击清除后回到输入框；创建弹窗的 Enter 回退处理不会提交仍处于 IME marked/composition 状态的文本。

Linux headless 测试通过真实 GPUI event dispatch 与 `EntityInputHandler` UTF-16 接口验证菜单、清除按钮、中日韩和 emoji 的组合提交路径。该测试不等同于在各 OS 实际输入法下检查候选窗口或屏幕阅读器；这些仍需独立人工验证。

### 7. 紧凑窗口和长文本验收

两种样例均支持 `--compare-window` 以 960×620 逻辑像素打开；macOS / Windows 的原生窗口截图使用此模式，Linux 同时保留 100%、150% 与匹配的紧凑亮暗色截图。Focus Desk 中栏显示有界标题和两行备注摘要，侧栏检视器保持完整文本、独立滚动条和固定操作区，不因输入长备注而把删除按钮挤出窗口。

```bash
cargo run -p demo -- --compare-window --layout-stress --appearance=light
```

`--layout-stress` 仅向普通示例数据加入可重复的中文、日文、韩文、英文和长标识符。真实 X11 脚本通过鼠标滚轮滚动详情、点击固定的删除确认按钮并取消，不使用替代绘图。测试仍不代表各 OS 生产环境中所有字体、输入法和 DPI 配置下的逐像素一致性。

### 8. 胶囊尺寸与字体视觉契约

`CapsuleMetrics` 定义调用者给定高度的可见胶囊，颜色、禁用、选中状态不更改字体、字号、字重、行箱、内边距。按钮/分段可见滑块/Badge/Token chip 的同规格同标签共享一个字形 advance 的偶数物理像素包络；分段外轨额外增加两个独立2px内缩，不能把外轨与内胶囊混为一谈。带图标、快捷键、可移除芯片和指定最小/满宽的控件属于组合内容，宽度应为其内容组加对称留白。标签按实际字体回退和字形边界做有界的物理网格光学修正：Open Sans 使用内嵌字体真实轮廓；中日韩原生回退字形的 advance 跨平台保持相同，但后端轮廓报告不完全相同，统一采用保守 ideographic em 字面框度量布局与视觉中心，仍渲染实际原生字形。其他回退字体优先使用平台可用真实轮廓。保留原生 GPUI 文本与无障碍标签。

```bash
cargo run -p gallery -- --capsule-audit --appearance=light
cargo run -p gallery -- --capsule-audit --audit-large-sizes --audit-text=large --appearance=dark
```
实际 audit 截图由 Linux 100/150%、macOS 和 Windows 运行真实控件生成。Linux 覆盖四种正文字体密度、调用者选择的15/40/45/50px高度和亮暗主题，macOS / Windows 覆盖标准字体及大号字体；原生桌面的 DPI 以真实窗口回报为准。启用 `MACOS_UI_CAPSULE_AUDIT=1` 后记录绝对画布测得的真实逻辑坐标；`scripts/measure-capsules.py` 读取原始 PNG，输出实际物理边界和墨迹中心偏差 CSV。字体回退不同仍可能造成跨平台字形差异，不能把原生抗锯齿 differences 当作布局不一致。

验收脚本要求所有预期画面存在，检查同组八种控件尺寸、语义状态及图标/文字组合的实际墨迹中心（±2 物理像素），并记录栅格反差估计。Popup 含有色圆形图标，测量其完整图标+文字组而非仅白色箭头。灰色禁用分段仍保留原尺寸和选中状态，但无可交互高光/动画；栅格反差不是 WCAG 名义色值合规证明，名义色值对比度另有主题单元测试。

### 9. 胶囊圆鼻的紧凑文字排布

同字号控件不需要将左右半圆全部留空。共享 `CapsuleMetrics` 使用与实际 G⁴ 圆鼻相同的曲率半径、分段嵌套的最不利法向内缩以及字形/图标高度来计算 `R - sqrt((R-c)²-y²)` 保守留白；法向目标间隙 `c` 为 2 logical px 加半个物理像素。正常标签同规格共用留白，异常高的实际字形可增大安全空间；高度不变，文字胶囊的最小可见宽高比为 1.5:1（向上对齐偶数物理像素），避免短标签变成圆形；纯图标按钮仍允许圆形，明确的更大内容宽度自然增长。真实审计 CSV 同时记录像素墨迹到 GPU 实际曲线（原生采样）的距离，覆盖单字母、单中文、带重音/下伸字形及长文本截断。

### 10. 开发者自定义整数高度（无标准档位）

库不定义 Xs/Sm/Md/Xl 或隐式默认高度。开发者必须在创建控件时给出明确的 `ControlHeight`，也是绑定应用或主题高度策略的类型。任意正的 5px 倍数都可用；非 5 倍数和零返回清晰的 `InvalidControlHeight` 错误，而非默默改高度。名义字号严格等于 height × 3/5（整数），DPI 只将实际渲染边界对齐到最近物理像素。不因全局正文大小偏好擅自改变显式控件高度。

```rust
use ui_kit::{Button, ControlHeight, Badge};
let h = ControlHeight::new(45)?; // 任意开发者选择的合法逻辑像素
let button = Button::new("save", "保存", h).primary();
let badge = Badge::new("状态", h);
```

其他共享尺寸构造器（SegmentedControl、TokenField、PopUpButton、TextField、ComboBox、ColorWell 等）同样要求显式高度；SegmentedControl、TabBar 的高度指可见滑块，外轨增加自身法向内缩。文字胶囊最小宽高比 1.5:1，图标-only 可为圆形；更长的内容及真实 G⁴ 安全留白可以自然增加宽度。真实字形墨迹高不等于名义字号。

示例应用自由定义自己的高度，而不是库支持的标准档。审计可直接运行任意两个合法高度：

```bash
cargo run -p gallery -- --capsule-audit --audit-heights=15,40 --appearance=light
cargo run -p gallery -- --capsule-audit --audit-heights=45,50 --appearance=dark
```

极小高度由调用者自行决定，5/10px 仅保证合法数值与数学比例，不宣称真实易读。15px 的9px名义字号可包含比em更高的重音/下伸字形，实图会单独报告顶底距离和曲线端部距离；原高字号不被静默改动，曲线端部仍要求至少2物理像素的墨迹中心间隙。正常高度≥20px的完整轮廓验收门槛不变。
