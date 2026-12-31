//! Focus Desk sidebar and unified workspace toolbar.

use super::*;

impl DemoApp {
    #[allow(clippy::too_many_arguments)]
    fn render_sidebar_row(
        &self,
        id: impl Into<SharedString>,
        icon: AnyElement,
        label: &'static str,
        badge: Option<usize>,
        selected: bool,
        tokens: &ThemeTokens,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let e = cx.entity().clone();
        let corner = tokens.corner(px(10.0));
        let bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            gpui::transparent_black()
        };
        let hover_bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            tokens.control.fill_ghost_hover
        };
        let label_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.primary
        };
        let badge_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.secondary
        };

        let selected_border = if selected && tokens.mode.is_dark() {
            Some((tokens.control.accent_tinted_rim, px(1.0)))
        } else {
            None
        };

        let focus_tokens = tokens.clone();
        gpui_base::Button::new(id.into())
            .selected(selected)
            .accessibility_label(label)
            .relative()
            .w_full()
            .h(px(30.0))
            .px(px(10.0))
            .rounded(px(10.0))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(9.0))
            .hover(|s| s)
            .focus_visible(move |s| ui_kit::focus::apply_focus_ring(s, &focus_tokens))
            .child(interactive_continuous_layer(
                corner,
                bg,
                hover_bg,
                false,
                selected_border,
                None,
            ))
            .on_click(move |_, _, cx| {
                e.update(cx, |this, cx| on_click(this, cx));
            })
            .child(div().relative().flex_shrink_0().child(icon))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(label_color)
                    .child(label),
            )
            .when_some(badge, |row, count| {
                row.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .min_w(px(16.0))
                        .text_right()
                        .text_size(px(11.0))
                        .line_height(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(badge_color)
                        .child(count.to_string()),
                )
            })
    }

    pub(super) fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let total = self.tasks.len();
        let done = self.tasks.iter().filter(|t| t.completed).count();
        let active = total.saturating_sub(done);
        let ratio = if total == 0 {
            0.0
        } else {
            done as f32 / total as f32
        };

        let insets = PlatformContext::global(cx)
            .titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let native_traffic_lights = insets.placement == WindowControlsPlacement::LeadingNative;
        let show_traffic_lights = insets.render_custom_window_controls;


        let section_header = |title: &'static str| {
            div()
                .px(px(10.0))
                .pt(px(10.0))
                .pb(px(4.0))
                .text_size(px(11.0))
                .line_height(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens.text.secondary)
                .child(title)
        };

        let icon_color = |selected: bool| {
            if selected {
                tokens.control.sidebar_selection_text
            } else {
                tokens.control.accent
            }
        };

        let mut tag_rows = div().flex().flex_col().gap(px(2.0));
        tag_rows = tag_rows.child(self.render_sidebar_row(
            "sb-tag-all",
            div()
                .w(px(15.0))
                .h(px(15.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .relative()
                        .w(px(8.0))
                        .h(px(8.0))
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(px(8.0)),
                            None,
                            Some((tokens.text.secondary, px(1.3))),
                            None,
                        )),
                )
                .into_any_element(),
            "全部标签",
            None,
            self.tag_filter.is_none() && self.nav != NavSection::Settings,
            &tokens,
            |this, cx| {
                this.tag_filter = None;
                if this.nav == NavSection::Settings {
                    this.nav = NavSection::All;
                }
                cx.notify();
            },
            cx,
        ));

        for (idx, (tag, label)) in DEMO_TAGS.iter().enumerate() {
            let tag = *tag;
            let count = self.tasks.iter().filter(|t| t.tag == tag).count();
            let selected = self.tag_filter == Some(tag) && self.nav != NavSection::Settings;
            tag_rows = tag_rows.child(self.render_sidebar_row(
                format!("sb-tag-{}", idx),
                div()
                    .w(px(15.0))
                    .h(px(15.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(TagDot::new(tag))
                    .into_any_element(),
                label,
                Some(count),
                selected,
                &tokens,
                move |this, cx| {
                    this.tag_filter = Some(tag);
                    if this.nav == NavSection::Settings {
                        this.nav = NavSection::All;
                    }
                    cx.notify();
                },
                cx,
            ));
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_r = self.effective_outer_radius(window, cx);
        let outer_spec = tokens.corner(outer_r);
        let sb_pad = grid.snap(px(8.0));
        let top_bar_h = if is_floating {
            px(52.0) - sb_pad
        } else {
            px(52.0)
        };

        let sidebar_inner = div()
            .relative()
            .flex_1()
            .min_w_0()
            .w_full()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            // Top macOS chrome zone (aligns optically on exact same axis as the right 52px toolbar)
            .child(
                div()
                    .h(top_bar_h)
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    // macOS already has native controls. Reserve their safe area instead of
                    // drawing a second set over them (including when fullscreen hides them).
                    .when(native_traffic_lights, |bar| {
                        bar.child(div().w(insets.leading).h_full().flex_shrink_0())
                    })
                    .when(show_traffic_lights, |bar| {
                        bar.child(div().pl(grid.snap(px(6.0))).h_full().child(TrafficLights::new()))
                    })
                    .when(!show_traffic_lights, |bar| {
                        bar.child(
                            div()
                                .pl(px(16.0))
                                .text_size(px(14.0))
                                .line_height(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tokens.text.titlebar)
                                .child("Focus Desk"),
                        )
                    })
                    .child(drag_spacer().flex_1()),
            )
            // Navigation sections (single inner wrapper prevents Taffy flex-shrink overlap)
            .child(
                div()
                    .id("demo-sidebar-nav")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .px(px(10.0))
                            .pb(px(10.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(section_header("任务视图"))
                            .child(self.render_sidebar_row(
                                "sb-nav-all",
                                render_vector_icon(
                                    SidebarIcon::Inbox,
                                    icon_color(self.nav == NavSection::All),
                                ),
                                "全部任务",
                                Some(total),
                                self.nav == NavSection::All,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::All;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.render_sidebar_row(
                                "sb-nav-active",
                                render_vector_icon(
                                    SidebarIcon::Clock,
                                    icon_color(self.nav == NavSection::Active),
                                ),
                                "进行中",
                                Some(active),
                                self.nav == NavSection::Active,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Active;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.render_sidebar_row(
                                "sb-nav-done",
                                render_vector_icon(
                                    SidebarIcon::CheckCircle,
                                    icon_color(self.nav == NavSection::Completed),
                                ),
                                "已完成",
                                Some(done),
                                self.nav == NavSection::Completed,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Completed;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(section_header("标签"))
                            .child(tag_rows)
                            .child(section_header("偏好"))
                            .child(self.render_sidebar_row(
                                "sb-nav-settings",
                                render_vector_icon(
                                    SidebarIcon::Sliders,
                                    icon_color(self.nav == NavSection::Settings),
                                ),
                                "外观与窗口",
                                None,
                                self.nav == NavSection::Settings,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Settings;
                                    cx.notify();
                                },
                                cx,
                            )),
                    ),
            )
            // Completion progress footer card — mathematically concentric with outer window & floating sidebar
            .child({
                let footer_pad = if is_floating {
                    grid.snap(px(8.0))
                } else {
                    grid.snap(px(12.0))
                };
                let total_inset = if is_floating {
                    sb_pad + footer_pad
                } else {
                    footer_pad
                };
                let outer_r_f32: f32 = outer_r.into();
                let total_inset_f32: f32 = total_inset.into();
                let (card_spec, card_dilate, card_r) =
                    if !window.is_maximized() && outer_r_f32 >= total_inset_f32 + 6.0 {
                        (
                            outer_spec.inset(total_inset),
                            total_inset,
                            px(outer_r_f32 - total_inset_f32),
                        )
                    } else {
                        let fallback_r = if is_floating {
                            let sb_r = if !window.is_maximized() && outer_r_f32 > f32::from(sb_pad) + 6.0 {
                                outer_r_f32 - f32::from(sb_pad)
                            } else {
                                14.0
                            };
                            px((sb_r - f32::from(footer_pad)).max(6.0))
                        } else {
                            px((outer_r_f32 - f32::from(footer_pad)).max(8.0))
                        };
                        (tokens.corner(fallback_r), px(0.0), fallback_r)
                    };
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .px(footer_pad)
                    .pb(footer_pad)
                    .child(
                        div()
                            .relative()
                            .px(px(12.0))
                            .py(px(10.0))
                            .rounded(card_r)
                            .flex()
                            .flex_col()
                            .gap(px(7.0))
                            .child(concentric_liquid_glass_layer(
                                card_spec,
                                card_dilate,
                                tokens.glass.platter_bg,
                                tokens.glass.platter_top_sheen,
                                tokens.glass.platter_outer_rim,
                                tokens.glass.platter_specular_rim,
                                tokens.glass.platter_specular_fade,
                                hairline,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .line_height(px(14.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("整体进度"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(5.0))
                                            .child(CircularProgress::small(ratio))
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .line_height(px(16.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tokens.text.primary)
                                                    .child(format!("{:.0}%", ratio * 100.0)),
                                            ),
                                    ),
                            )
                            .child(div().relative().child(ProgressBar::new(ratio).height(px(5.0))))
                            .child(
                                div()
                                    .relative()
                                    .text_size(px(11.0))
                                    .line_height(px(14.0))
                                    .text_color(tokens.text.secondary)
                                    .child(format!("已完成 {} / {} 项任务", done, total)),
                            ),
                    )
            });

        match self.sidebar_style {
            SidebarStyle::EdgeToEdge => div()
                .relative()
                .w(px(236.0))
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .child(g4_corners_fill_layer(
                    outer_spec,
                    sidebar_background(&tokens),
                    true,
                    false,
                    false,
                    true,
                ))
                .child(sidebar_inner)
                .child(
                    div()
                        .relative()
                        .w(hairline)
                        .h_full()
                        .flex_shrink_0()
                        .bg(tokens.border.hairline),
                )
                .into_any_element(),
            SidebarStyle::Floating => {
                // Exact normal-offset G⁴ contour concentric with the outer window (`0.000px` corner
                // gap drift at every angle), floating ABOVE the unified seamless window canvas with
                // full unclipped drop shadow and zero right-edge splice.
                let outer_r_f32: f32 = outer_r.into();
                let sb_pad_f32: f32 = sb_pad.into();
                let (sb_spec, sb_dilate, sb_r) =
                    if !window.is_maximized() && outer_r_f32 > sb_pad_f32 + 6.0 {
                        (
                            outer_spec.inset(sb_pad),
                            sb_pad,
                            px(outer_r_f32 - sb_pad_f32),
                        )
                    } else {
                        let r = px(14.0);
                        (tokens.corner(r), px(0.0), r)
                    };
                let shadow_r = px(f32::from(sb_r) * 1.15);
                div()
                    .relative()
                    .size_full()
                    .rounded(shadow_r)
                    .flex()
                    .flex_col()
                    .shadow(tokens.glass.floating_sidebar_shadow.clone())
                    .child(concentric_liquid_glass_layer(
                        sb_spec,
                        sb_dilate,
                        tokens.glass.floating_sidebar_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    ))
                    .child(sidebar_inner)
                    .into_any_element()
            }
        }
    }

    pub(super) fn render_workspace_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();

        let visible_count = self.filtered_tasks().len();
        let (title, subtitle) = match self.nav {
            NavSection::All => (
                "全部任务",
                self.tag_filter
                    .map(|t| format!("{} 项 · 标签「{}」", visible_count, tag_label(t)))
                    .unwrap_or_else(|| format!("{} 项任务", visible_count)),
            ),
            NavSection::Active => ("进行中", format!("{} 项待完成", visible_count)),
            NavSection::Completed => ("已完成", format!("{} 项已归档", visible_count)),
            NavSection::Settings => ("外观与窗口", "主题、强调色与纯硬件 G⁴ 轮廓".into()),
        };

        let entity_theme = cx.entity().clone();
        let modal_handle = self.modal_handle.clone();
        let icon_fg = tokens.text.secondary;
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_spec = tokens.corner(self.effective_outer_radius(window, cx));
        let toolbar_bg: Background = if self.nav == NavSection::Settings {
            tokens.surface.l1_content.into()
        } else {
            tokens.surface.l1_card.into()
        };

        div()
            .relative()
            .w_full()
            .h(px(52.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            // In Floating mode, let the unified seamless window canvas flow uninterrupted under
            // the toolbar so there is zero vertical seam at the floating sidebar's right edge.
            .when(!is_floating, |bar| {
                bar.child(g4_corners_fill_layer(
                    outer_spec,
                    toolbar_bg,
                    false,
                    true,
                    false,
                    false,
                ))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    // Title + subtle subtitle (centered cleanly on CJK optical axis, truncates at 860px)
                    .child(
                        drag_spacer()
                            .min_w_0()
                            .overflow_hidden()
                            .pl(px(20.0))
                            .pr(px(12.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(16.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .pt(px(1.0))
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(tokens.text.secondary)
                                    .child(subtitle),
                            ),
                    )
                    // Draggable empty space
                    .child(drag_spacer().flex_1())
                    // Right toolbar controls (unified 25px macOS desktop regular control scale)
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .pr(px(16.0))
                            .when(self.nav != NavSection::Settings, |bar| {
                                bar.child(
                                    div().w(px(180.0)).child(
                                        TextField::new("demo-search", &self.search_input, chosen_height(25))
                                            .search()
                                            .clear_accessibility_label("清除搜索")
                                            .accessibility_label("搜索任务"),
                                    ),
                                )
                            })
                            // Crisp 25×25 circular Liquid Glass icon button matching adjacent 25px controls
                            .child({
                                let focus_tokens = tokens.clone();
                                let tip_text = if is_dark {
                                    "切换至浅色外观"
                                } else {
                                    "切换至深色外观"
                                };
                                let orb_top = Hsla {
                                    a: (tokens.glass.platter_bg.a + 0.14).min(0.96),
                                    ..tokens.glass.platter_bg
                                };
                                div()
                                    .id("toolbar-theme-toggle-wrap")
                                    .tooltip(Tooltip::builder(tip_text))
                                    .child(
                                        gpui_base::Button::new("toolbar-theme-toggle")
                                            .accessibility_label(tip_text)
                                            .relative()
                                            .w(px(25.0))
                                            .h(px(25.0))
                                            .rounded(px(12.5))
                                            .shadow(tokens.glass.platter_shadow.clone())
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|s| s)
                                            .focus_visible(move |s| {
                                                ui_kit::focus::apply_focus_ring(s, &focus_tokens)
                                            })
                                            .child(interactive_glass_layer(
                                                ContinuousCornerSpec::circle(px(25.0)),
                                                orb_top,
                                                tokens.glass.platter_bg,
                                                tokens.glass.platter_hover_bg,
                                                tokens.glass.platter_hover_bg,
                                                tokens.glass.platter_bottom_shade,
                                                tokens.glass.platter_outer_rim,
                                                tokens.glass.platter_specular_rim,
                                                tokens.glass.platter_specular_fade,
                                                hairline,
                                                false,
                                            ))
                                            .on_click(move |_, window, cx| {
                                                let next = if is_dark {
                                                    AppearanceChoice::Light
                                                } else {
                                                    AppearanceChoice::Dark
                                                };
                                                entity_theme.update(cx, |this, cx| {
                                                    this.set_appearance_choice(next, window, cx);
                                                });
                                            })
                                            .child(
                                                div()
                                                    .relative()
                                                    .child(render_theme_icon(is_dark, icon_fg)),
                                            ),
                                    )
                            })
                            .when(self.nav != NavSection::Settings, |bar| {
                                bar.child(
                                    div()
                                        .id("toolbar-new-task-wrap")
                                        .tooltip(Tooltip::builder("创建新任务"))
                                        .child(
                                            Button::new(
                                                "toolbar-new-task",
                                                "+ 新建",
                                                chosen_height(25),
                                            )
                                            .primary()
                                            .on_click(move |_, window, cx| {
                                                modal_handle.open(window, cx);
                                            }),
                                        ),
                                )
                            }),
                    ),
            )
            // Crisp 1 physical-pixel toolbar bottom hairline — inset cleanly in Floating mode so
            // it never collides into the floating Liquid Glass sidebar's right border.
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
    }
}
