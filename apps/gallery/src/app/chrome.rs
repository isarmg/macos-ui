//! Gallery window chrome: unified workspace toolbar, floating/inset sidebar, and content shell.

use super::*;

impl GalleryApp {
    pub(super) fn render_workspace_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let platform = PlatformContext::global(cx);
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let sidebar_visible = self.state.preferences.sidebar_visible;
        let insets = platform.titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let show_in_window_menu = platform.menu_host_mode() == MenuHostMode::InWindowTrigger;
        let sim_inactive = self.state.preferences.simulate_inactive;
        let section = self.state.active_section;
        let current_appearance = match self.state.preferences.appearance {
            AppearancePreference::System => "system",
            AppearancePreference::Light => "light",
            AppearancePreference::Dark => "dark",
        };
        let new_item_shortcut = platform.format_display_shortcut(&LogicalShortcut::primary("n"));
        let sidebar_shortcut = platform.format_display_shortcut(&LogicalShortcut::primary("b"));

        let entity = cx.entity().clone();
        let entity_menu = cx.entity().clone();
        let entity_appearance = cx.entity().clone();
        let entity_inactive = cx.entity().clone();
        let outer_spec = tokens.corner(effective_window_outer_radius(window, px(26.0), cx));
        let icon_color = tokens.text.secondary;

        div()
            .relative()
            .w_full()
            .h(px(52.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .when(!is_floating, |bar| {
                bar.child(g4_corners_fill_layer(
                    outer_spec,
                    tokens.surface.l1_content,
                    !sidebar_visible,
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
                    // When the sidebar is hidden, keep macOS Traffic Lights accessible in the top-left.
                    .when(!sidebar_visible, |bar| {
                        bar.when(!insets.render_custom_window_controls, |b| {
                            b.child(div().w(insets.leading).h_full().flex_shrink_0())
                        })
                        .when(insets.render_custom_window_controls, |b| {
                            b.child(div().pl(px(14.0)).h_full().child(TrafficLights::new()))
                        })
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .pl(if sidebar_visible { px(16.0) } else { px(8.0) })
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("tb-toggle-sb-wrap")
                                    .tooltip(Tooltip::builder(if sidebar_visible {
                                        "隐藏侧边栏"
                                    } else {
                                        "显示侧边栏"
                                    }))
                                    .child(
                                        Button::new("tb-toggle-sidebar", "切换侧边栏", chosen_height(25))
                                            .ghost()
                                            .circular(true)
                                            .leading_icon(
                                                Icon::new(IconName::SidebarLeft)
                                                    .size(px(15.0))
                                                    .color(icon_color),
                                            )
                                            .on_click(move |_, window, cx| {
                                                entity.update(cx, |this, cx| {
                                                    this.toggle_sidebar(window, cx)
                                                });
                                            }),
                                    ),
                            )
                            .when(show_in_window_menu, |bar| {
                                let menu_focus = self.app_menu_focus.clone();
                                bar.child(
                                    Popover::new("app-menu-popover")
                                        .menu_style()
                                        .track_focus(&menu_focus)
                                        .anchor(PopoverAnchor::BottomLeft)
                                        .trigger(
                                            Button::new("app-menu-trigger", "应用菜单", chosen_height(25))
                                                .ghost()
                                                .circular(true)
                                                .leading_icon(
                                                    Icon::new(IconName::Ellipsis)
                                                        .size(px(14.0))
                                                        .color(icon_color),
                                                ),
                                        )
                                        .content(move |_pop_state, _window, cx| {
                                            let pop_entity = cx.entity().clone();
                                            let pop_entity_cmd = pop_entity.clone();
                                            let pop_entity_sb = pop_entity.clone();
                                            let pop_entity_inact = pop_entity.clone();
                                            let pop_entity_prefs = pop_entity.clone();
                                            let e1 = entity_menu.clone();
                                            let e2 = entity_menu.clone();
                                            let e3 = entity_menu.clone();
                                            let e4 = entity_menu.clone();
                                            let e5 = entity_menu.clone();
                                            let platform = PlatformContext::global(cx);
                                            let sc_new = new_item_shortcut.clone();
                                            let sc_cmd = platform.format_display_shortcut(
                                                &LogicalShortcut::primary("k"),
                                            );
                                            let sc_sb = sidebar_shortcut.clone();
                                            let sc_inact = platform.format_display_shortcut(
                                                &LogicalShortcut::primary_shift("i"),
                                            );
                                            let sc_prefs = platform.format_display_shortcut(
                                                &LogicalShortcut::primary(","),
                                            );
                                            MenuList::new()
                                                .keyboard_navigation("app-menu-selection", &menu_focus)
                                                .min_width(px(220.0))
                                                .item(
                                                    MenuItem::new("menu-new-doc", "新建条目")
                                                        .shortcut(sc_new)
                                                        .on_select(move |window, cx| {
                                                            pop_entity.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e1.update(cx, |this, cx| {
                                                                this.modal_handle.open(window, cx);
                                                            });
                                                        }),
                                                )
                                                .item(
                                                    MenuItem::new("menu-cmd-palette", "命令面板…")
                                                        .shortcut(sc_cmd)
                                                        .on_select(move |window, cx| {
                                                            pop_entity_cmd.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e3.update(cx, |this, cx| {
                                                                this.command_palette_open = true;
                                                                cx.notify();
                                                            });
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    MenuItem::new("menu-toggle-sb", "切换侧边栏")
                                                        .shortcut(sc_sb)
                                                        .on_select(move |window, cx| {
                                                            pop_entity_sb.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e2.update(cx, |this, cx| {
                                                                this.toggle_sidebar(window, cx)
                                                            });
                                                        }),
                                                )
                                                .item(
                                                    MenuItem::new("menu-toggle-inactive", "模拟失焦")
                                                        .shortcut(sc_inact)
                                                        .on_select(move |window, cx| {
                                                            pop_entity_inact.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e4.update(cx, |this, cx| {
                                                                this.toggle_simulated_inactive(
                                                                    window, cx,
                                                                )
                                                            });
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    MenuItem::new("menu-prefs", "偏好设置…")
                                                        .shortcut(sc_prefs)
                                                        .on_select(move |window, cx| {
                                                            pop_entity_prefs.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e5.update(cx, |this, cx| {
                                                                this.state
                                                                    .preferences
                                                                    .sidebar_visible = true;
                                                                this.last_action_log =
                                                                    "在侧边栏调整外观、字体和窗口设置"
                                                                        .into();
                                                                cx.notify();
                                                            });
                                                        }),
                                                )
                                        }),
                                )
                            }),
                    )
                    // Draggable title zone
                    .child(
                        drag_spacer()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .pl(px(10.0))
                            .pr(px(12.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(15.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(section.title()),
                            ),
                    )
                    // Trailing unified 25px controls
                    .child({
                        let e_cmd = cx.entity().clone();
                        let sc_k = platform.format_display_shortcut(&LogicalShortcut::primary("k"));
                        div()
                            .flex_shrink_0()
                            .pr(px(16.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                Button::new("tb-cmd-palette", "命令面板", chosen_height(25))
                                    .glass()
                                    .leading_icon(
                                        Icon::new(IconName::Search)
                                            .size(px(12.0))
                                            .color(tokens.text.secondary),
                                    )
                                    .shortcut_hint(sc_k)
                                    .on_click(move |_, _, cx| {
                                        e_cmd.update(cx, |this, cx| {
                                            this.command_palette_open = true;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                SegmentedControl::new(
                                    "tb-appearance-seg",
                                    [
                                        SegmentItem::new("system", "自动"),
                                        SegmentItem::new("light", "浅色"),
                                        SegmentItem::new("dark", "深色"),
                                    ],
                                    current_appearance,
                                    chosen_height(25),
                                )
                                .on_change(move |val, window, cx| {
                                    let pref = match val.as_ref() {
                                        "light" => AppearancePreference::Light,
                                        "dark" => AppearancePreference::Dark,
                                        _ => AppearancePreference::System,
                                    };
                                    entity_appearance.update(cx, |this, cx| {
                                        this.set_appearance(pref, window, cx);
                                    });
                                }),
                            )
                            .child(
                                Button::new(
                                    "tb-sim-inactive",
                                    if sim_inactive { "失焦中" } else { "模拟失焦" },
                                    chosen_height(25),
                                )
                                .variant(if sim_inactive {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                })
                                .on_click(move |_, window, cx| {
                                    entity_inactive.update(cx, |this, cx| {
                                        this.toggle_simulated_inactive(window, cx);
                                    });
                                }),
                            )
                            .child(
                                div()
                                    .relative()
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(tokens.radius.badge)
                                    .font(platform.font_stack().mono_font())
                                    .text_size(tokens.typography.footnote)
                                    .text_color(tokens.text.secondary)
                                    .child(continuous_layer(
                                        tokens.corner(tokens.radius.badge),
                                        Some(tokens.control.track_well),
                                        None,
                                        None,
                                    ))
                                    .child(div().relative().child(format!("{}% DPI", grid.scale_percent()))),
                            )
                    }),
            )
            // Inset 1px physical hairline in Floating mode so it never collides with the sidebar.
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
    }

    pub(super) fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_section = self.state.active_section;
        let platform = PlatformContext::global(cx);
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let insets = platform.titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let outer_r = effective_window_outer_radius(window, px(26.0), cx);
        let outer_spec = tokens.corner(outer_r);
        let sb_pad = grid.snap(px(8.0));
        let top_bar_h = if is_floating {
            px(52.0) - sb_pad
        } else {
            px(52.0)
        };

        let mut nav_group = SidebarGroup::new("COMPONENT GALLERY");
        for section in SidebarSection::ALL {
            let section = *section;
            let selected = active_section == section;
            let entity = cx.entity().clone();
            let icon_col = if selected {
                tokens.control.sidebar_selection_text
            } else {
                tokens.control.accent
            };
            nav_group = nav_group.child(
                SidebarItem::new(format!("nav-{:?}", section), section.title())
                    .leading_icon(
                        Icon::new(section_icon_name(section))
                            .size(px(14.0))
                            .weight(IconWeight::Regular)
                            .color(icon_col),
                    )
                    .selected(selected)
                    .on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| {
                            window.focus(&this.focus, cx);
                            this.state.dispatch(AppCommand::SelectSection(section));
                            cx.notify();
                        });
                    }),
            );
        }

        let current_clarity = if tokens.reduce_transparency {
            "tinted"
        } else {
            match GlassClarity::from_frost(tokens.glass_frost) {
                GlassClarity::Clear => "clear",
                GlassClarity::Balanced => "balanced",
                GlassClarity::Tinted | GlassClarity::Opaque => "tinted",
            }
        };
        let entity_clarity = cx.entity().clone();
        let entity_frost = cx.entity().clone();
        let entity_reduce_tr = cx.entity().clone();
        let current_frost = tokens.glass_frost;
        let reduce_transparency = tokens.reduce_transparency;

        let entity_sb_style = cx.entity().clone();
        let current_accent = tokens.accent_color;
        let swatch_d = grid.snap_even(px(16.0));
        let dot_d = grid.snap_even(px(6.0));
        let accent_swatches_row = {
            let mut row = div()
                .px(px(6.0))
                .pt(px(6.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0));
            for &acc in AccentColor::ALL {
                let col = ui_theme::accent_swatch(acc, tokens.mode);
                let selected = acc == current_accent;
                let e_acc = cx.entity().clone();
                row = row.child(
                    div()
                        .id(format!("sb-accent-{:?}", acc))
                        .relative()
                        .flex_shrink_0()
                        .w(swatch_d)
                        .h(swatch_d)
                        .rounded(swatch_d * 0.5)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(swatch_d),
                            Some(col),
                            Some((Hsla::from(rgba(0x00000024)), hairline)),
                            None,
                        ))
                        .when(selected, |d| {
                            d.child(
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
                        })
                        .on_click(move |_, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|theme, cx| {
                                    theme.set_accent_color(acc, cx);
                                });
                                this.last_action_log = format!("系统强调色: {}", acc.label()).into();
                                cx.notify();
                            });
                        }),
                );
            }
            // Custom brand accent swatches (demonstrating arbitrary `AccentColor::custom_hex`)
            for (cid, label, hex) in [
                ("teal", "品牌青 (#00C7BE)", 0x00C7BEu32),
                ("indigo", "品牌靛 (#5E5CE6)", 0x5E5CE6u32),
            ] {
                let acc = AccentColor::custom_hex(hex);
                let col = ui_theme::accent_swatch(acc, tokens.mode);
                let selected = acc == current_accent;
                let e_acc = cx.entity().clone();
                row = row.child(
                    div()
                        .id(format!("sb-accent-custom-{}", cid))
                        .relative()
                        .flex_shrink_0()
                        .w(swatch_d)
                        .h(swatch_d)
                        .rounded(swatch_d * 0.5)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(swatch_d),
                            Some(col),
                            Some((Hsla::from(rgba(0x00000024)), hairline)),
                            None,
                        ))
                        .when(selected, |d| {
                            d.child(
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
                        })
                        .on_click(move |_, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|theme, cx| {
                                    theme.set_custom_accent(hex, cx);
                                });
                                this.last_action_log = format!("自定义品牌色: {}", label).into();
                                cx.notify();
                            });
                        }),
                );
            }
            row
        };

        let tree_group = {
            let e_ws = cx.entity().clone();
            let e_cr = cx.entity().clone();
            let e_sel1 = cx.entity().clone();
            let e_sel2 = cx.entity().clone();
            let ws_open = self.tree_workspace_open;
            let cr_open = self.tree_crates_open;
            let icon_col = tokens.text.secondary;
            SidebarGroup::new("OUTLINE TREE (L0–L2)").child(
                SidebarTreeNode::new(
                    SidebarItem::new("tree-ws", "macos-ui")
                        .level(0)
                        .leading_icon(Icon::new(IconName::Folder).size(px(14.0)).color(icon_col))
                        .expandable(ws_open, move |next, _, cx| {
                            e_ws.update(cx, |this, cx| {
                                this.tree_workspace_open = next;
                                cx.notify();
                            });
                        }),
                    ws_open,
                )
                .child(
                    SidebarTreeNode::new(
                        SidebarItem::new("tree-crates", "crates")
                            .level(1)
                            .leading_icon(Icon::new(IconName::Folder).size(px(14.0)).color(icon_col))
                            .expandable(cr_open, move |next, _, cx| {
                                e_cr.update(cx, |this, cx| {
                                    this.tree_crates_open = next;
                                    cx.notify();
                                });
                            }),
                        cr_open,
                    )
                    .child(
                        SidebarItem::new("tree-uikit", "ui-kit")
                            .level(2)
                            .leading_icon(
                                Icon::new(IconName::Document).size(px(13.0)).color(icon_col),
                            )
                            .badge("38")
                            .on_click(move |_, _, cx| {
                                e_sel1.update(cx, |this, cx| {
                                    this.last_action_log = "Tree L2: crates/ui-kit".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        SidebarItem::new("tree-uitheme", "ui-theme")
                            .level(2)
                            .leading_icon(
                                Icon::new(IconName::Document).size(px(13.0)).color(icon_col),
                            )
                            .badge("G⁴")
                            .on_click(move |_, _, cx| {
                                e_sel2.update(cx, |this, cx| {
                                    this.last_action_log = "Tree L2: crates/ui-theme".into();
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
        };

        let footer_card = {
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
                    let fallback_r = px(10.0);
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
                        .w_full()
                        .min_w_0()
                        .overflow_hidden()
                        .px(px(11.0))
                        .py(px(8.0))
                        .rounded(card_r)
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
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
                                .w_full()
                                .min_w_0()
                                .truncate()
                                .text_size(tokens.typography.caption)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(tokens.text.secondary)
                                .child("纯硬件 G⁴ · SF Pro / PingFang SC"),
                        )
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .min_w_0()
                                .truncate()
                                .text_size(tokens.typography.caption1)
                                .text_color(tokens.text.tertiary)
                                .child(format!(
                                    "{:?} · {:?} · {}% DPI",
                                    tokens.mode,
                                    tokens.activity,
                                    grid.scale_percent()
                                )),
                        ),
                )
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
            // Top macOS chrome zone aligned on the exact same optical axis as the right 52px toolbar
            .child(
                div()
                    .h(top_bar_h)
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .when(!insets.render_custom_window_controls, |bar| {
                        bar.child(div().w(insets.leading).h_full().flex_shrink_0())
                    })
                    .when(insets.render_custom_window_controls, |bar| {
                        bar.child(div().pl(grid.snap(px(6.0))).h_full().child(TrafficLights::new()))
                    })
                    .child(drag_spacer().flex_1()),
            )
            // Sidebar Search Field
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .px(px(10.0))
                    .pb(px(8.0))
                    .child(
                        TextField::new("sidebar-search", &self.search_input, chosen_height(25))
                            .search()
                            .clear_accessibility_label("清除搜索")
                            .accessibility_label("搜索文档"),
                    ),
            )
            // Scrollable navigation & glass controls (single inner wrapper prevents Taffy flex-shrink overlap)
            .child(
                div()
                    .id("gallery-sidebar-scroll")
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
                            .gap(px(10.0))
                            .child(nav_group)
                            .child(tree_group)
                            .child(
                                SidebarGroup::new("LIQUID GLASS & ACCENT")
                                    .child(
                                        div().w_full().min_w_0().px(px(2.0)).pt(px(2.0)).child(
                                            SegmentedControl::new(
                                                "sidebar-clarity-seg",
                                                [
                                                    SegmentItem::new("clear", "清透")
                                                        .disabled(reduce_transparency),
                                                    SegmentItem::new("balanced", "均衡")
                                                        .disabled(reduce_transparency),
                                                    SegmentItem::new("tinted", "磨砂")
                                                        .disabled(reduce_transparency),
                                                ],
                                                current_clarity,
                                                chosen_height(20),
                                            )
                                            .on_change(move |val, _, cx| {
                                                let clarity = match val.as_ref() {
                                                    "clear" => GlassClarity::Clear,
                                                    "tinted" => GlassClarity::Tinted,
                                                    _ => GlassClarity::Balanced,
                                                };
                                                entity_clarity.update(cx, |this, cx| {
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_glass_clarity(clarity, cx);
                                                    });
                                                    this.last_action_log = format!(
                                                        "Liquid Glass 通透模式: {}",
                                                        clarity.label()
                                                    )
                                                    .into();
                                                    cx.notify();
                                                });
                                            }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(6.0)).child(
                                            Slider::new("sidebar-frost-slider", current_frost)
                                                .label("玻璃磨砂度 (Frost)")
                                                .readout(format!(
                                                    "{}%",
                                                    (current_frost * 100.0).round() as u32
                                                ))
                                                .disabled(reduce_transparency)
                                                .on_change(move |val, _, cx| {
                                                    entity_frost.update(cx, |this, cx| {
                                                        cx.update_global::<ThemeState, _>(
                                                            |theme, cx| {
                                                                theme.set_glass_frost(val, cx);
                                                            },
                                                        );
                                                        this.last_action_log = format!(
                                                            "Liquid Glass 不透明度调至 {}%",
                                                            (val * 100.0).round() as u32
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(4.0)).child(
                                            Switch::new("sidebar-floating-mode", is_floating)
                                                .compact(true)
                                                .label("同心悬浮侧栏")
                                                .on_change(move |checked, _, _, cx| {
                                                    entity_sb_style.update(cx, |this, cx| {
                                                        this.sidebar_style = if checked {
                                                            SidebarStyle::Floating
                                                        } else {
                                                            SidebarStyle::EdgeToEdge
                                                        };
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(4.0)).child(
                                            Switch::new(
                                                "sidebar-reduce-transparency",
                                                reduce_transparency,
                                            )
                                            .compact(true)
                                            .label("降低透明度")
                                            .on_change(move |checked, _, _, cx| {
                                                entity_reduce_tr.update(cx, |this, cx| {
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_reduce_transparency(checked, cx);
                                                    });
                                                    this.last_action_log = if checked {
                                                        "已开启「降低透明度」：全部玻璃切换为高对比实色"
                                                    } else {
                                                        "已关闭「降低透明度」：恢复半透明液态玻璃"
                                                    }
                                                    .into();
                                                    cx.notify();
                                                });
                                            }),
                                        ),
                                    )
                                    .child(accent_swatches_row),
                            ),
                    ),
            )
            .child(footer_card);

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

    pub(super) fn render_main_content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let section = self.state.active_section;

        div()
            .relative()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .child(
                div()
                    .id("gallery-main-scroll")
                    .size_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.content_scroll)
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .gap(px(20.0))
                            // Section header + live status readout
                            .child(
                                div()
                                    .w_full()
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(16.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(5.0))
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.caption2)
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tokens.control.sidebar_selection_text)
                                                    .child("MACOS UI  /  DESIGN LIBRARY"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.large_title)
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(tokens.text.primary)
                                                    .child(section.title()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.body)
                                                    .text_color(tokens.text.secondary)
                                                    .child(section.subtitle()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .max_w(px(260.0))
                                            .min_w_0()
                                            .flex_shrink_0()
                                            .px(px(12.0))
                                            .py(px(6.0))
                                            .rounded(tokens.radius.control)
                                            .text_size(tokens.typography.caption)
                                            .text_color(tokens.text.secondary)
                                            .child(continuous_layer(
                                                tokens.corner(tokens.radius.control),
                                                Some(tokens.surface.l1_subtle),
                                                Some((tokens.border.subtle, grid.hairline())),
                                                None,
                                            ))
                                            .child(div().relative().child(self.last_action_log.clone())),
                                    ),
                            )
                            .child(div().w_full().flex_shrink_0().child(Separator::horizontal()))
                            // Section body
                            .child(match section {
                                SidebarSection::Overview => {
                                    self.render_overview_section(window, cx).into_any_element()
                                }
                                SidebarSection::Controls => {
                                    self.render_controls_section(window, cx).into_any_element()
                                }
                                SidebarSection::InputsAndIme => {
                                    self.render_inputs_section(window, cx).into_any_element()
                                }
                                SidebarSection::ListsAndScroll => {
                                    self.render_lists_section(window, cx).into_any_element()
                                }
                                SidebarSection::Overlays => {
                                    self.render_overlays_section(window, cx).into_any_element()
                                }
                                SidebarSection::DpiAndHairline => {
                                    self.render_dpi_section(window, cx).into_any_element()
                                }
                            }),
                    ),
            )
            .child(OverlayScrollbar::vertical(&self.content_scroll))
    }
}
