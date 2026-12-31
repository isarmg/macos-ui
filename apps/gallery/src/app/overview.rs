//! Gallery Overview section: L0/L1/L2 surface hierarchy and window focus activity showcase.

use super::*;

impl GalleryApp {
    pub(super) fn render_overview_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);

        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .gap(px(20.0))
            // 3-tier surface showcase (L0 / L1 / L2)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_stretch()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .gap(px(14.0))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .p(px(16.0))
                            .rounded(tokens.radius.card)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(continuous_layer(
                                tokens.corner(tokens.radius.card),
                                Some(tokens.surface.l0_sidebar_tint),
                                Some((tokens.border.hairline, grid.hairline())),
                                None,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("L0  /  窗口底板"),
                            )
                            .child(
                                div()
                                    .relative()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("纯净平铺底板与同心悬浮液态玻璃，安静地承载工具栏与侧栏。"),
                            ),
                    )
                    .child(
                        l1_card(&tokens, grid)
                            .flex_1()
                            .min_w_0()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("L1  /  内容表面"),
                            )
                            .child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("正文、列表与表单的高对比阅读面。"),
                            ),
                    )
                    .child(
                        div().flex_1().min_w_0().flex().flex_col().child(
                            l2_elevated_panel(
                                &tokens,
                                grid,
                                tokens.radius.popover,
                                div()
                                    .p(px(16.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("L2  /  浮动表面"),
                                    )
                                    .child(
                                        div()
                                            .text_size(tokens.typography.body_sm)
                                            .text_color(tokens.text.secondary)
                                            .child("柔和层级阴影、连续圆角与清晰边界。"),
                                    ),
                            )
                            .flex_1(),
                        ),
                    ),
            )
            // Compact all-in-one preview of core components
            .child(self.render_controls_section(window, cx))
            .child(self.render_inputs_section(window, cx))
            .child(self.render_overlays_section(window, cx))
    }
}
