//! Focus Desk macOS System Settings appearance & material customization view.

use super::*;

impl DemoApp {
    fn render_appearance_thumb(
        &self,
        id: &'static str,
        label: &'static str,
        choice: AppearanceChoice,
        tokens: &ThemeTokens,
        grid: PhysicalPixelGrid,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.appearance == choice;
        let e = cx.entity().clone();
        let border_color = if selected {
            tokens.control.accent
        } else {
            tokens.border.control
        };
        let outer_w = grid.snap_even(px(86.0));
        let outer_h = grid.snap_even(px(56.0));
        let pad = grid.snap(px(3.0));
        let outer_spec = tokens.corner(px(11.0));
        // True analytic inward normal-offset G⁴ curve so all 4 edges + 45° corners are strictly equidistant.
        let inner_spec = outer_spec.inset(pad);
        let bar_spec = tokens.capsule_corner(px(4.0));

        let thumb_half_fill = |fill: Hsla, left_side: bool| {
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    // Expand all 4 sides by `pad` so `inner_spec = outer_spec.inset(pad)` lands
                    // its sharp center seam flush on `bounds` while its outer corners trace the
                    // exact `pad` inward normal offset of `outer_spec`.
                    let outer_bounds = Bounds {
                        origin: point(bounds.origin.x - pad, bounds.origin.y - pad),
                        size: size(
                            bounds.size.width + pad * 2.0,
                            bounds.size.height + pad * 2.0,
                        ),
                    };
                    if let Some(path) = inner_spec.build_corners_fill_path(
                        outer_bounds,
                        left_side,
                        !left_side,
                        !left_side,
                        left_side,
                    ) {
                        window.paint_path(path, fill);
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element()
        };

        let mini_bar = |w: f32, h: f32, color: Hsla| {
            div()
                .relative()
                .w(px(w))
                .h(px(h))
                .child(continuous_layer(bar_spec, Some(color), None, None))
        };

        let mini_window = match choice {
            AppearanceChoice::Light => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .w(px(26.0))
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_row()
                        .gap(px(2.5))
                        .child(thumb_half_fill(Hsla::from(rgba(0xE3E4E8FF)), true))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0x28C840FF)))),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0xFFFFFFFF)), false))
                        .child(mini_bar(28.0, 5.0, Hsla::from(rgba(0xD8D8DCFF))))
                        .child(mini_bar(38.0, 4.0, Hsla::from(rgba(0xEBEBF0FF))))
                        .child(mini_bar(22.0, 4.0, tokens.control.accent)),
                ),
            AppearanceChoice::Dark => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .w(px(26.0))
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_row()
                        .gap(px(2.5))
                        .child(thumb_half_fill(Hsla::from(rgba(0x28282CFF)), true))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0x28C840FF)))),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0x1C1C1EFF)), false))
                        .child(mini_bar(28.0, 5.0, Hsla::from(rgba(0x48484CFF))))
                        .child(mini_bar(38.0, 4.0, Hsla::from(rgba(0x323236FF))))
                        .child(mini_bar(22.0, 4.0, tokens.control.accent)),
                ),
            AppearanceChoice::System => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0xF6F6F6FF)), true))
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_row()
                                .gap(px(2.5))
                                .child(div().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                                .child(div().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF)))),
                        )
                        .child(mini_bar(24.0, 4.0, Hsla::from(rgba(0xD2D2D7FF))))
                        .child(mini_bar(18.0, 4.0, tokens.control.accent)),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0x1E1E20FF)), false))
                        .child(mini_bar(24.0, 4.0, Hsla::from(rgba(0x48484CFF))))
                        .child(mini_bar(18.0, 4.0, tokens.control.accent)),
                ),
        };

        div()
            .id(id)
            .cursor_pointer()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                e.update(cx, |this, cx| {
                    this.set_appearance_choice(choice, window, cx);
                });
            })
            .child(
                div()
                    .relative()
                    .w(outer_w)
                    .h(outer_h)
                    .p(pad)
                    .child(continuous_layer(
                        outer_spec,
                        None,
                        Some((border_color, if selected { px(2.0) } else { grid.hairline() })),
                        None,
                    ))
                    .child(mini_window),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if selected {
                        tokens.text.primary
                    } else {
                        tokens.text.secondary
                    })
                    .child(label),
            )
    }

    pub(super) fn render_settings_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let is_dark = tokens.mode.is_dark();

        let radius_val = match self.outer_radius.round() as i32 {
            14 => "14",
            18 => "18",
            22 => "22",
            _ => "26",
        };
        let e_rad = cx.entity().clone();

        let rim_val = match self.outer_rim {
            OuterRimStyle::Specular => "specular",
            OuterRimStyle::Crisp => "crisp",
            OuterRimStyle::Borderless => "none",
        };
        let e_rim = cx.entity().clone();

        let sb_val = match self.sidebar_style {
            SidebarStyle::EdgeToEdge => "edge",
            SidebarStyle::Floating => "floating",
        };
        let e_sb = cx.entity().clone();
        let e_frost = cx.entity().clone();

        let swatch_d = grid.snap_even(px(20.0));
        let dot_d = grid.snap_even(px(7.0));
        let mut accent_dots = div().flex().flex_row().items_center().gap(grid.snap(px(10.0)));
        for (idx, accent) in AccentColor::ALL.iter().enumerate() {
            let accent = *accent;
            let active = tokens.accent_color == accent;
            let color = accent_swatch_color(accent, is_dark);
            let e_acc = cx.entity().clone();
            accent_dots = accent_dots.child(
                div()
                    .id(format!("accent-swatch-{}", idx))
                    .relative()
                    .w(swatch_d)
                    .h(swatch_d)
                    .flex_shrink_0()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(continuous_layer(
                        ContinuousCornerSpec::circle(swatch_d),
                        Some(color),
                        Some((Hsla::from(rgba(0x00000020)), grid.hairline())),
                        None,
                    ))
                    .on_click(move |_, _, cx| {
                        cx.update_global::<ThemeState, _>(|theme, cx| {
                            theme.set_accent_color(accent, cx);
                        });
                        e_acc.update(cx, |_, cx| cx.notify());
                    })
                    .when(active, |dot| {
                        dot.child(
                            div()
                                .relative()
                                .w(dot_d)
                                .h(dot_d)
                                .child(continuous_layer(
                                    ContinuousCornerSpec::circle(dot_d),
                                    Some(gpui::white()),
                                    None,
                                    None,
                                )),
                        )
                    }),
            );
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_spec = tokens.corner(self.effective_outer_radius(window, cx));
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(!is_floating, |el| {
                el.child(g4_corners_fill_layer(
                    outer_spec,
                    tokens.surface.l1_content,
                    false,
                    false,
                    true,
                    false,
                ))
            })
            .child(
                div()
                    .id("settings-scroll")
                    .relative()
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.settings_scroll)
                    .child(
                        div()
                            .w_full()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(620.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(16.0))
                            // Group 1: macOS Appearance + Accent Swatches (FormSection / FormRow)
                            .child(
                                FormSection::new()
                                    .title("外观与主题")
                                    .row(
                                        FormRow::new("外观")
                                            .leading(FormAvatar::service(IconName::Sun))
                                            .subtitle("点击缩略图切换浅色、深色或跟随系统")
                                            .trailing(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .gap(px(12.0))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-light",
                                                        "浅色",
                                                        AppearanceChoice::Light,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    ))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-dark",
                                                        "深色",
                                                        AppearanceChoice::Dark,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    ))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-system",
                                                        "自动",
                                                        AppearanceChoice::System,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    )),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("强调色")
                                            .leading(FormAvatar::service(IconName::Sparkles))
                                            .subtitle(format!("当前：{}", tokens.accent_color.label()))
                                            .trailing(accent_dots),
                                    ),
                            )
                            // Group 2: Pure Hardware G⁴ Window Contour & Liquid Glass (FormSection / FormRow)
                            .child({
                                let e_clarity = cx.entity().clone();
                                let clarity_val = match GlassClarity::from_frost(tokens.glass_frost) {
                                    GlassClarity::Clear => "clear",
                                    GlassClarity::Balanced => "balanced",
                                    GlassClarity::Tinted | GlassClarity::Opaque => "tinted",
                                };
                                let e_ic = cx.entity().clone();
                                let increased = tokens.increased_contrast;

                                FormSection::new()
                                    .title("纯硬件 G⁴ 轮廓与液态玻璃")
                                    .row(
                                        FormRow::new("最外圈圆角半径")
                                            .leading(FormAvatar::service(IconName::SidebarLeft))
                                            .subtitle("实时调整窗口纯硬件 G⁴（1.8243R）连续圆角，侧边栏自动法向等距内偏")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-outer-radius",
                                                    [
                                                        SegmentItem::new("14", "14px"),
                                                        SegmentItem::new("18", "18px"),
                                                        SegmentItem::new("22", "22px"),
                                                        SegmentItem::new("26", "26px"),
                                                    ],
                                                    radius_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let r = match val.as_ref() {
                                                        "14" => 14.0,
                                                        "18" => 18.0,
                                                        "22" => 22.0,
                                                        _ => 26.0,
                                                    };
                                                    e_rad.update(cx, |this, cx| {
                                                        this.outer_radius = r;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("最外圈轮廓描边")
                                            .subtitle("自定义最外圈 1px 物理发丝线与细微内高光")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-outer-rim",
                                                    [
                                                        SegmentItem::new("specular", "精致高光"),
                                                        SegmentItem::new("crisp", "清晰轮廓"),
                                                        SegmentItem::new("none", "极简无框"),
                                                    ],
                                                    rim_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let style = match val.as_ref() {
                                                        "crisp" => OuterRimStyle::Crisp,
                                                        "none" => OuterRimStyle::Borderless,
                                                        _ => OuterRimStyle::Specular,
                                                    };
                                                    e_rim.update(cx, |this, cx| {
                                                        this.outer_rim = style;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("侧边栏样式")
                                            .subtitle("悬浮玻璃展示 macOS 27 同心液态玻璃层次，亦可切换为通栏磨砂")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-sidebar-style",
                                                    [
                                                        SegmentItem::new("floating", "悬浮玻璃"),
                                                        SegmentItem::new("edge", "通栏磨砂"),
                                                    ],
                                                    sb_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let style = if val.as_ref() == "floating" {
                                                        SidebarStyle::Floating
                                                    } else {
                                                        SidebarStyle::EdgeToEdge
                                                    };
                                                    e_sb.update(cx, |this, cx| {
                                                        this.sidebar_style = style;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("液态玻璃通透预设")
                                            .subtitle("一键切换 Clear（清透）/ Balanced（均衡）/ Tinted（高磨砂）光学层次")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-glass-clarity",
                                                    [
                                                        SegmentItem::new("clear", "清透"),
                                                        SegmentItem::new("balanced", "均衡"),
                                                        SegmentItem::new("tinted", "磨砂"),
                                                    ],
                                                    clarity_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let clarity = match val.as_ref() {
                                                        "clear" => GlassClarity::Clear,
                                                        "tinted" => GlassClarity::Tinted,
                                                        _ => GlassClarity::Balanced,
                                                    };
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_glass_clarity(clarity, cx);
                                                    });
                                                    e_clarity.update(cx, |this, cx| {
                                                        this.glass_frost = clarity.frost();
                                                        cx.notify();
                                                    });
                                                }),
                                            )
                                            .body(
                                                Slider::new("settings-glass-frost", self.glass_frost)
                                                    .label("液态玻璃磨砂度（Glass Frost）")
                                                    .readout(format!(
                                                        "{:.0}%",
                                                        self.glass_frost * 100.0
                                                    ))
                                                    .on_change(move |val, _, cx| {
                                                        cx.update_global::<ThemeState, _>(
                                                            |theme, cx| {
                                                                theme.set_glass_frost(val, cx);
                                                            },
                                                        );
                                                        e_frost.update(cx, |this, cx| {
                                                            this.glass_frost = val;
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("增强对比度（Apple 27 辅助功能）")
                                            .leading(FormAvatar::service(IconName::Eye))
                                            .subtitle("强化描边与次级文字对比，并显示开关 I / ○ 辅助标记")
                                            .trailing(
                                                Switch::new(
                                                    "settings-increased-contrast",
                                                    increased,
                                                )
                                                .on_change(move |checked, _, _, cx| {
                                                    cx.update_global::<ThemeState, _>(
                                                        |theme, cx| {
                                                            theme.set_increased_contrast(
                                                                checked, cx,
                                                            );
                                                        },
                                                    );
                                                    e_ic.update(cx, |_, cx| cx.notify());
                                                }),
                                            ),
                                    )
                            }),
                            ),
                    ),
            )
            .child(OverlayScrollbar::vertical(&self.settings_scroll).id("settings-scrollbar"))
    }
}
