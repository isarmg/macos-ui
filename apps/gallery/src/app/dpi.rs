//! Gallery DPI & Hairline Grid section: physical-pixel snapping and G4 curvature comb.

use super::*;

impl GalleryApp {
    pub(super) fn render_dpi_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline_f32: f32 = grid.hairline().into();
        let hairline = grid.hairline();

        let render_curve_card = |title: &'static str,
                                 subtitle: &'static str,
                                 radius: gpui::Pixels| {
            let spec = ContinuousCornerSpec::new(radius, CornerCurve::AppleHardwareG4);
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .h(px(156.0))
                        .child(curvature_comb_preview(
                            spec,
                            tokens.surface.l1_subtle,
                            tokens.text.primary,
                            tokens.control.accent,
                            tokens.text.tertiary.opacity(0.65),
                            vec![px(8.0), px(16.0)],
                            hairline,
                        )),
                )
                .child(
                    div()
                        .text_size(tokens.typography.body)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens.text.primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.secondary)
                        .child(subtitle),
                )
        };

        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                l1_card(&tokens, grid)
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mac 硬件纯 G⁴ 连续圆角（实时曲率梳 κ(s) + 法向等距内壳 C + t·N_in）"),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("全系统统一采用 Mac mini / Studio 纯硬件 G⁴（α = 0.0，d = 1.8243R）：曲率从直边 0 平滑爬升至 45° 顶点 1/R，内层采用严格法向等距偏移，全角度壁厚处处相等无月牙畸变。"),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .gap(px(14.0))
                            .child(render_curve_card(
                                "紧凑卡片 R = 16px",
                                "d ≈ 29.2px · 8px / 16px 同心内壳",
                                px(16.0),
                            ))
                            .child(render_curve_card(
                                "悬浮面板 R = 26px",
                                "d ≈ 47.4px · 窗口 / 弹窗标准半径",
                                px(26.0),
                            ))
                            .child(render_curve_card(
                                "大圆角壳体 R = 36px",
                                "d ≈ 65.7px · 45° 零圆弧纯 G⁴ 拼接",
                                px(36.0),
                            )),
                    ),
            )
            .child(
                l1_card(&tokens, grid)
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!(
                                "多 DPI 物理像素发丝线验收标尺（当前缩放: {}% · 1 物理像素 = {:.4} logical px）",
                                grid.scale_percent(),
                                hairline_f32
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("精确 1 物理像素 hairline（125% / 150% 下仍保持单像素锐利不发灰）："),
                            )
                            .child(Separator::horizontal()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("对照组：未对齐的逻辑 1.0px 线条（125% / 150% 下抗锯齿变粗）："),
                            )
                            .child(div().w_full().h(px(1.0)).bg(tokens.border.hairline)),
                    ),
            )
    }
}
