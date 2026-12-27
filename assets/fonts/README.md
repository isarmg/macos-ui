# Portable typography

`ui_kit::init(cx)` 内嵌默认字体，无需安装系统字体即可使用 Latin 与等宽字形。Open Sans 1.10（常规、半粗、粗体、斜体）采用 Apache License 2.0；Noto Sans Mono 2.006（常规）采用 SIL Open Font License 1.1。未修改的字体文件取自 Debian 的系统字体包，并保留原版权信息和完整许可证，见 `portable/`。

中文覆盖首先使用 Noto Sans CJK SC / Noto Sans SC，随后回退到 PingFang SC、Microsoft YaHei UI、Hiragino Sans GB 等系统字体。为了让中文也尽量统一，可安装同版本的 [Noto CJK](https://github.com/notofonts/noto-cjk) 字体（SC 常规至粗体）；也可将合法提供的字体文件放在本目录顶层，运行时会扫描 .otf、.ttf、.ttc，或经应用的 `init_with_fonts(cx, embedded_fonts)` 传入。CJK 完整字库较大，当前未将它纳入仓库，故未安装一致字体时 CJK 字形仍可能因平台而异。

`FontStack::apple_unified()` 保留给确有合法字体授权的应用调用。仓库不分发 Apple 专有字体，也不要求用户从 macOS 系统中复制字体。

## Bundled fonts
- Open Sans, version 1.10, Google Corporation, [Apache-2.0](portable/LICENSE-OpenSans.txt).
- Noto Sans Mono, version 2.006, Google LLC, [OFL-1.1](portable/LICENSE-NotoSansMono.txt).
