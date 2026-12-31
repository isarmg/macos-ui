//! Gallery Controls section: buttons, pickers, sliders, segmented controls, and icon showcase.

use super::*;

impl GalleryApp {
    pub(super) fn render_controls_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let entity_btn = cx.entity().clone();
        let entity_seg = cx.entity().clone();
        let entity_density = cx.entity().clone();
        let density_key = match self.density_demo.get() {15=>"15",25=>"25",40=>"40",_=>"50"};
        let active_size = self.density_demo;
        let platform = PlatformContext::global(cx);
        let save_hint = platform.format_display_shortcut(&PRIMARY_DEMO);

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.title2)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("按钮与控件"),
                            )
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("一致的视觉权重、触达范围与交互状态"),
                            ),
                    )
                    .child(
                        SegmentedControl::new(
                            "density-picker",
                            [
                                SegmentItem::new("15", "15px"),
                                SegmentItem::new("25", "25px"),
                                SegmentItem::new("40", "40px"),
                                SegmentItem::new("50", "50px"),
                            ],
                            density_key,
                            chosen_height(20),
                        )
                        .on_change(move |val, _, cx| {
                            entity_density.update(cx, |this, cx| {
                                this.density_demo = match val.as_ref() {
                                    "15" => chosen_height(15),
                                    "40" => chosen_height(40),
                                    "50" => chosen_height(50),
                                    _ => chosen_height(25),
                                };
                                cx.notify();
                            });
                        }),
                    ),
            )
            .child(
                div()
                    .text_size(tokens.typography.caption2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.secondary)
                    .child("01  操作层级 · ACTIONS"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("btn-primary-demo-wrap")
                            .tooltip(Tooltip::builder_with_shortcut("触发主要操作", save_hint))
                            .child(
                                Button::new("btn-primary-demo", "主要操作", active_size)
                                    .primary()
                                    .on_click(move |_, _, cx| {
                                        entity_btn.update(cx, |this, cx| this.activate_primary(cx));
                                    }),
                            ),
                    )
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-secondary-demo", "次级操作", active_size)
                            .secondary()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "点击次级操作按钮 (Secondary)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-tinted-demo", "强调", active_size)
                            .tinted()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "点击强调按钮 (Tinted)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-glass-demo", "液态玻璃", active_size)
                            .glass()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "点击液态玻璃按钮 (Glass)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-ghost-demo", "轻按钮", active_size)
                            .ghost()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "点击轻按钮 (Ghost)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-destructive-tinted-demo", "移除", active_size)
                            .destructive_tinted()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "点击柔和危险按钮 (DestructiveTinted)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-destructive-demo", "删除…", active_size)
                            .destructive_quiet()
                            .on_click(move |_, window, cx| {
                                e.update(cx, |this, cx| {
                                    this.stacked_alert_handle.open(window, cx);
                                    this.last_action_log = "打开危险操作确认弹窗".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child({
                        let e = cx.entity().clone();
                        Button::new("btn-confirm-danger-demo", "确认删除", active_size)
                            .destructive()
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.last_action_log = "触发确认删除 (Destructive)".into();
                                    cx.notify();
                                });
                            })
                    })
                    .child(
                        Button::new("btn-disabled-demo", "禁用", active_size)
                            .secondary()
                            .disabled(true),
                    ),
            )
            .child(Separator::horizontal())
            .child(
                div()
                    .text_size(tokens.typography.caption2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.secondary)
                    .child("02  选择与调节 · SELECTION"),
            )
            .child({
                let e_cb1 = cx.entity().clone();
                let e_cb2 = cx.entity().clone();
                let e_r0 = cx.entity().clone();
                let e_r1 = cx.entity().clone();
                let e_st_inc = cx.entity().clone();
                let e_st_dec = cx.entity().clone();
                let step_val = self.stepper_radius;
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(14.0))
                            .child(
                                Checkbox::new("demo-cb-hairline", self.checkbox_hairline)
                                    .label("物理 1px 对齐")
                                    .on_change(move |st, _, _, cx| {
                                        e_cb1.update(cx, |this, cx| {
                                            this.checkbox_hairline = st;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Checkbox::new("demo-cb-mixed", self.checkbox_mixed)
                                    .label("混合态 (Mixed)")
                                    .on_change(move |st, _, _, cx| {
                                        e_cb2.update(cx, |this, cx| {
                                            this.checkbox_mixed = st;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Radio::new("demo-rad-0", self.radio_tab_mode == 0)
                                    .label("标签页")
                                    .on_change(move |_, _, _, cx| {
                                        e_r0.update(cx, |this, cx| {
                                            this.radio_tab_mode = 0;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Radio::new("demo-rad-1", self.radio_tab_mode == 1)
                                    .label("独立窗")
                                    .on_change(move |_, _, _, cx| {
                                        e_r1.update(cx, |this, cx| {
                                            this.radio_tab_mode = 1;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                Stepper::new("demo-stepper", format!("{} pt", step_val), chosen_height(25))
                                    .on_increment(move |_, cx| {
                                        e_st_inc.update(cx, |this, cx| {
                                            this.stepper_radius = (this.stepper_radius + 1).min(48);
                                            cx.notify();
                                        });
                                    })
                                    .on_decrement(move |_, cx| {
                                        e_st_dec.update(cx, |this, cx| {
                                            this.stepper_radius = this.stepper_radius.saturating_sub(1).max(4);
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(div().w(px(88.0)).child(ProgressBar::new(step_val as f32 / 48.0)))
                            .child(TagDot::new(FinderTagColor::Orange))
                            .child(TagDot::new(FinderTagColor::Blue))
                            .child(Badge::new("macOS 27", chosen_height(20))),
                    )
            })
            .child(Separator::horizontal())
            .child({
                let entity_sw1 = cx.entity().clone();
                let entity_sw2 = cx.entity().clone();
                let entity_sl = cx.entity().clone();
                let frost_val = tokens.glass_frost;
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(16.0))
                            .child(
                                Switch::new("demo-sw-frost", self.switch_auto_frost)
                                    .label("标准开关 (Switch)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_sw1.update(cx, |this, cx| {
                                            this.switch_auto_frost = checked;
                                            this.last_action_log =
                                                format!("macOS 27 Switch: {}", if checked { "开" } else { "关" })
                                                    .into();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Switch::new("demo-sw-haptics", self.switch_haptics)
                                    .compact(true)
                                    .label("紧凑开关 (36×18pt)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_sw2.update(cx, |this, cx| {
                                            this.switch_haptics = checked;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child({
                                let e_ic = cx.entity().clone();
                                Switch::new("demo-sw-contrast", tokens.increased_contrast)
                                    .compact(true)
                                    .label("增强对比度 (AX)")
                                    .on_change(move |checked, _, _, cx| {
                                        cx.update_global::<ThemeState, _>(|theme, cx| {
                                            theme.set_increased_contrast(checked, cx);
                                        });
                                        e_ic.update(cx, |this, cx| {
                                            this.last_action_log = format!(
                                                "Apple 27 增强对比度: {}",
                                                if checked { "开" } else { "关" }
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                            }),
                    )
                    .child(
                        div()
                            .w(px(220.0))
                            .child(
                                Slider::new("demo-glass-slider", frost_val)
                                    .disabled(tokens.reduce_transparency)
                                    .label("液态玻璃磨砂度 (Frost)")
                                    .readout(format!("{}%", (frost_val * 100.0).round() as u32))
                                    .on_change(move |v, _, cx| {
                                        entity_sl.update(cx, |this, cx| {
                                            cx.update_global::<ThemeState, _>(|theme, cx| {
                                                theme.set_glass_frost(v, cx);
                                            });
                                            this.last_action_log =
                                                format!("玻璃磨砂度: {}%", (v * 100.0).round() as u32).into();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
            })
            .child(Separator::horizontal())
            .child({
                let e_pop = cx.entity().clone();
                let e_cw = cx.entity().clone();
                let e_disc = cx.entity().clone();
                let e_tick = cx.entity().clone();
                let tick_val = self.tick_density;
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        PopUpButton::new(
                                            "demo-popup-scale",
                                            [
                                                PopUpOption::new("100%", "100% · 标准"),
                                                PopUpOption::new("125%", "125% · 推荐"),
                                                PopUpOption::new("150%", "150% · 精细"),
                                                PopUpOption::new("200%", "200% · Retina"),
                                            ],
                                            self.popup_scale.clone(),
                                            chosen_height(25),
                                        )
                                        .on_change(move |val, _, cx| {
                                            e_pop.update(cx, |this, cx| {
                                                this.popup_scale = val.clone();
                                                this.last_action_log = format!("PopUpButton 选中: {}", val).into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        ColorWell::new("demo-color-well", self.well_color, chosen_height(25))
                                            .hex_label(self.well_hex.clone())
                                            .on_change(move |col, hex, _, cx| {
                                                e_cw.update(cx, |this, cx| {
                                                    this.well_color = col;
                                                    this.well_hex = hex.clone();
                                                    this.last_action_log = format!("ColorWell 选色: {}", hex).into();
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            )
                            .child({
                                let e_rate = cx.entity().clone();
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        RatingControl::new("demo-rating", self.rating_stars)
                                            .on_change(move |stars, _, cx| {
                                                e_rate.update(cx, |this, cx| {
                                                    this.rating_stars = stars;
                                                    this.last_action_log =
                                                        format!("RatingControl 评分: {}/5", stars)
                                                            .into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(CapacityBar::new(7, 10))
                                    .child(CircularProgress::small(0.72))
                                    .child(CircularProgress::new(0.68).label("68%"))
                                    .child(Spinner::small().animated("demo-spinner-sm"))
                                    .child(Spinner::regular().animated("demo-spinner"))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(ProgressBar::new(0.68))
                            .child(ProgressBar::indeterminate("demo-indeterminate-bar")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.0))
                            .child(Badge::new("Neutral", chosen_height(20)))
                            .child(Badge::new("Accent", chosen_height(20)).accent())
                            .child(Badge::new("Verified", chosen_height(20)).success())
                            .child(Badge::new("125% DPI", chosen_height(20)).warning())
                            .child(Badge::new("Destructive", chosen_height(20)).destructive()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(10.0))
                            .child({
                                let e_split = cx.entity().clone();
                                let e_split_m = cx.entity().clone();
                                SplitButton::new("demo-split-primary", "导出快照", active_size)
                                    .primary()
                                    .leading_icon(
                                        Icon::new(IconName::ArrowUpRight)
                                            .size(px(13.0))
                                            .color(if tokens.mode.is_dark() {
                                                tokens.control.accent_tinted_text
                                            } else {
                                                tokens.text.on_accent
                                            }),
                                    )
                                    .on_click(move |_, _, cx| {
                                        e_split.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 触发主操作「导出快照」".into();
                                            cx.notify();
                                        });
                                    })
                                    .on_menu_click(move |_, _, cx| {
                                        e_split_m.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 点击右侧下拉选项".into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_sp2 = cx.entity().clone();
                                let e_sp2_m = cx.entity().clone();
                                SplitButton::new("demo-split-secondary", "共享", active_size)
                                    .secondary()
                                    .on_click(move |_, _, cx| {
                                        e_sp2.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 共享".into();
                                            cx.notify();
                                        });
                                    })
                                    .on_menu_click(move |_, _, cx| {
                                        e_sp2_m.update(cx, |this, cx| {
                                            this.last_action_log =
                                                "SplitButton: 展开共享目标菜单".into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_help = cx.entity().clone();
                                div()
                                    .id("demo-help-btn-wrap")
                                    .tooltip(Tooltip::builder("macOS 27 圆形 Help 按钮"))
                                    .child(Button::help("demo-help-btn").on_click(move |_, _, cx| {
                                        e_help.update(cx, |this, cx| {
                                            this.last_action_log = "点击 macOS 27 Help (?) 圆形按钮".into();
                                            cx.notify();
                                        });
                                    }))
                            })
                            .child({
                                let e_tri = cx.entity().clone();
                                DisclosureTriangle::new("demo-inline-tri", self.inline_triangle_open)
                                    .label("内联三角 (DisclosureTriangle)")
                                    .on_toggle(move |open, _, _, cx| {
                                        e_tri.update(cx, |this, cx| {
                                            this.inline_triangle_open = open;
                                            this.last_action_log = format!(
                                                "DisclosureTriangle: {}",
                                                if open { "展开" } else { "折叠" }
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_pd = cx.entity().clone();
                                let e_pd2 = cx.entity().clone();
                                PullDownButton::new("demo-pulldown-btn", "动作菜单", active_size)
                                    .leading_icon(
                                        Icon::new(IconName::Share)
                                            .size(px(13.0))
                                            .color(tokens.text.secondary),
                                    )
                                    .header("快捷操作")
                                    .item(
                                        MenuItem::new("pd-copy", "拷贝设计令牌")
                                            .leading_icon(Icon::new(IconName::Copy).size(px(12.0)))
                                            .on_select(move |_, cx| {
                                                e_pd.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "PullDownButton: 拷贝设计令牌".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .item(
                                        MenuItem::new("pd-dl", "导出资产包")
                                            .leading_icon(Icon::new(IconName::Download).size(px(12.0)))
                                            .on_select(move |_, cx| {
                                                e_pd2.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "PullDownButton: 导出资产包".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            })
                            .child({
                                let e_db = cx.entity().clone();
                                DisclosureButton::new(
                                    "demo-disclosure-btn",
                                    self.disclosure_btn_open,
                                    active_size,
                                )
                                .label(if self.disclosure_btn_open {
                                    "收起高级"
                                } else {
                                    "高级"
                                })
                                .on_toggle(move |open, _, _, cx| {
                                    e_db.update(cx, |this, cx| {
                                        this.disclosure_btn_open = open;
                                        this.last_action_log = format!(
                                            "DisclosureButton: {}",
                                            if open { "展开高级选项" } else { "收起高级选项" }
                                        )
                                        .into();
                                        cx.notify();
                                    });
                                })
                            })
                            .child({
                                let e_l = cx.entity().clone();
                                let e_r = cx.entity().clone();
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        ArrowButton::new("demo-arr-l", ArrowDirection::Left, active_size)
                                            .on_click(move |_, _, cx| {
                                                e_l.update(cx, |this, cx| {
                                                    this.last_action_log = "ArrowButton: 上一项".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        ArrowButton::new("demo-arr-r", ArrowDirection::Right, active_size)
                                            .on_click(move |_, _, cx| {
                                                e_r.update(cx, |this, cx| {
                                                    this.last_action_log = "ArrowButton: 下一项".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(16.0))
                            .child({
                                let e_cs = cx.entity().clone();
                                let cval = self.centered_slider_val;
                                let signed = ((cval - 0.5) * 200.0).round() as i32;
                                div().w(px(230.0)).child(
                                    Slider::new("demo-centered-slider", cval)
                                        .centered(true)
                                        .label("双极居中滑块 (Centered Slider)")
                                        .readout(format!("{:+}%", signed))
                                        .on_change(move |v, _, cx| {
                                            e_cs.update(cx, |this, cx| {
                                                this.centered_slider_val = v;
                                                cx.notify();
                                            });
                                        }),
                                )
                            })
                            .child({
                                let e_vs = cx.entity().clone();
                                let vval = self.vertical_slider_val;
                                Slider::new("demo-vertical-slider", vval)
                                    .vertical(px(96.0))
                                    .label("垂直")
                                    .readout(format!("{}%", (vval * 100.0).round() as u32))
                                    .on_change(move |v, _, cx| {
                                        e_vs.update(cx, |this, cx| {
                                            this.vertical_slider_val = v;
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_dial = cx.entity().clone();
                                let dval = self.dial_value;
                                CircularSlider::new("demo-dial-slider", dval)
                                    .diameter(px(42.0))
                                    .ticks(12)
                                    .label("旋钮 Dial")
                                    .readout(format!("{:.0}°", dval * 360.0))
                                    .on_change(move |v, _, cx| {
                                        e_dial.update(cx, |this, cx| {
                                            this.dial_value = v;
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_iw = cx.entity().clone();
                                let e_iw_clr = cx.entity().clone();
                                let populated = self.image_well_populated;
                                let mut well = ImageWell::new("demo-image-well")
                                    .size(px(168.0), px(96.0))
                                    .placeholder("点击加载示例封面")
                                    .on_click(move |_, _, cx| {
                                        e_iw.update(cx, |this, cx| {
                                            this.image_well_populated = !this.image_well_populated;
                                            this.last_action_log = if this.image_well_populated {
                                                "ImageWell: 已载入 OS 27 封面预览"
                                            } else {
                                                "ImageWell: 已切换为空槽位"
                                            }
                                            .into();
                                            cx.notify();
                                        });
                                    })
                                    .on_clear(move |_, cx| {
                                        e_iw_clr.update(cx, |this, cx| {
                                            this.image_well_populated = false;
                                            this.dropped_file_name = None;
                                            this.last_action_log = "ImageWell: 已清除图片".into();
                                            cx.notify();
                                        });
                                    })
                                    .on_file_drop({
                                        let e_drop = cx.entity().clone();
                                        move |paths, _, cx| {
                                            let first = paths
                                                .first()
                                                .and_then(|p| p.file_name())
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| "dropped_file".to_string());
                                            e_drop.update(cx, |this, cx| {
                                                this.image_well_populated = true;
                                                this.dropped_file_name = Some(first.clone().into());
                                                this.last_action_log = format!(
                                                    "ImageWell 系统拖放 {} 个文件: {}",
                                                    paths.len(),
                                                    first
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }
                                    });
                                if populated {
                                    let file_title = self
                                        .dropped_file_name
                                        .clone()
                                        .unwrap_or_else(|| "Tahoe_Hero.heic".into());
                                    well = well.preview(
                                        div()
                                            .size_full()
                                            .bg(tokens.control.accent_tinted_bg)
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(10.0))
                                            .child(
                                                AppIcon::new(IconName::Photo)
                                                    .size(px(36.0))
                                                    .style(if tokens.mode.is_dark() {
                                                        AppIconStyle::Tinted
                                                    } else {
                                                        AppIconStyle::Light
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        div()
                                                            .text_size(tokens.typography.caption)
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(tokens.text.primary)
                                                            .child(file_title),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(tokens.typography.caption1)
                                                            .text_color(tokens.text.secondary)
                                                            .child("3840 × 2160"),
                                                    ),
                                            ),
                                    );
                                }
                                well
                            }),
                    )
                    .child(
                        FormSection::new()
                            .title("FormSection / FormRow · 系统设置分组表单 + 矢量 Icon & OS 27 AppIcon")
                            .footer("OS 27 AppIcon 支持 Light / Dark / Tinted 三套外观；Icon 支持双色分层（Hierarchical）与光学线宽。")
                            .row(
                                FormRow::new("统一 GPU 矢量图标 (Icon)")
                                    .subtitle("基于 4 象限三次贝塞尔真圆与光学线宽缩放")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(10.0))
                                            .children(
                                                [
                                                    IconName::Sparkles,
                                                    IconName::Sun,
                                                    IconName::Moon,
                                                    IconName::Search,
                                                    IconName::Inbox,
                                                    IconName::Clock,
                                                    IconName::CheckCircle,
                                                    IconName::Sliders,
                                                    IconName::Folder,
                                                    IconName::Bell,
                                                    IconName::Gear,
                                                ]
                                                .into_iter()
                                                .map(|name| {
                                                    Icon::new(name)
                                                        .size(px(17.0))
                                                        .weight(IconWeight::Medium)
                                                        .color(tokens.control.accent)
                                                        .hierarchical()
                                                }),
                                            ),
                                    ),
                            )
                            .row({
                                let e_var = cx.entity().clone();
                                let v = self.var_icon_value;
                                FormRow::new("SF Symbols Multicolor & 可变数值 (Variable Value)")
                                    .leading(FormAvatar::service(IconName::Sparkles))
                                    .subtitle("拖动滑块实时驱动 Wi-Fi / 音量 / 信号格 / 电池电量分级渲染")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(Icon::new(IconName::Wifi).size(px(19.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::SpeakerWave).size(px(19.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::SignalBars).size(px(18.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::Battery).size(px(22.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::CheckCircle).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Warning).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Info).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Folder).size(px(20.0)).multicolor()),
                                    )
                                    .body(
                                        Slider::new("demo-var-icon-slider", v)
                                            .label("Variable Value 强度")
                                            .readout(format!("{}%", (v * 100.0).round() as u32))
                                            .on_change(move |next, _, cx| {
                                                e_var.update(cx, |this, cx| {
                                                    this.var_icon_value = next;
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            })
                            .row({
                                let e_fexp = cx.entity().clone();
                                FormRow::new("五档标准尺寸矩阵 (ControlSize: Mini → XL)")
                                    .leading(FormAvatar::circle("ML"))
                                    .subtitle("可折叠 FormRow · 点击左侧展开三角切换显示五档 Checkbox / Radio / Switch / Spinner")
                                    .expandable(
                                        "demo-form-size-row",
                                        self.form_row_expanded,
                                        move |next, _, cx| {
                                            e_fexp.update(cx, |this, cx| {
                                                this.form_row_expanded = next;
                                                cx.notify();
                                            });
                                        },
                                    )
                                    .body(
                                        div()
                                            .pt(px(4.0))
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(14.0))
                                            .children(
                                                [
                                                    (ControlSize::Mini, "Mini"),
                                                    (ControlSize::Small, "Sm"),
                                                    (ControlSize::Regular, "Rg"),
                                                    (ControlSize::Large, "Lg"),
                                                    (ControlSize::ExtraLarge, "XL"),
                                                ]
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, (sz, tag))| {
                                                    let e_cb = cx.entity().clone();
                                                    let e_rd = cx.entity().clone();
                                                    let e_sw = cx.entity().clone();
                                                    let cb_on = self.size_matrix_checked[i];
                                                    let rd_on = self.size_matrix_radio == i;
                                                    let sw_on = self.size_matrix_switch[i];
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .child(
                                                            Checkbox::new(
                                                                format!("sz-cb-{i}"),
                                                                if cb_on {
                                                                    CheckboxState::Checked
                                                                } else {
                                                                    CheckboxState::Unchecked
                                                                },
                                                            )
                                                            .control_size(sz)
                                                            .on_change(move |next, _, _, cx| {
                                                                e_cb.update(cx, |this, cx| {
                                                                    this.size_matrix_checked[i] =
                                                                        next == CheckboxState::Checked;
                                                                    this.last_action_log = format!(
                                                                        "尺寸矩阵 {tag} Checkbox: {:?}",
                                                                        next
                                                                    )
                                                                    .into();
                                                                    cx.notify();
                                                                });
                                                            }),
                                                        )
                                                        .child(
                                                            Radio::new(format!("sz-rd-{i}"), rd_on)
                                                                .control_size(sz)
                                                                .on_change(move |_, _, _, cx| {
                                                                    e_rd.update(cx, |this, cx| {
                                                                        this.size_matrix_radio = i;
                                                                        this.last_action_log = format!(
                                                                            "尺寸矩阵选中单选: {tag}"
                                                                        )
                                                                        .into();
                                                                        cx.notify();
                                                                    });
                                                                }),
                                                        )
                                                        .child(
                                                            Switch::new(format!("sz-sw-{i}"), sw_on)
                                                                .control_size(sz)
                                                                .on_change(move |next, _, _, cx| {
                                                                    e_sw.update(cx, |this, cx| {
                                                                        this.size_matrix_switch[i] =
                                                                            next;
                                                                        this.last_action_log = format!(
                                                                            "尺寸矩阵 {tag} Switch: {}",
                                                                            if next { "开" } else { "关" }
                                                                        )
                                                                        .into();
                                                                        cx.notify();
                                                                    });
                                                                }),
                                                        )
                                                        .child(Spinner::new().control_size(sz))
                                                        .child(
                                                            div()
                                                                .text_size(tokens.typography.caption1)
                                                                .text_color(tokens.text.tertiary)
                                                                .child(tag),
                                                        )
                                                }),
                                            ),
                                    )
                            })
                            .row(
                                FormRow::new("OS 27 多层应用图标 (AppIcon)")
                                    .subtitle("Light / Dark / Tinted 三态 · 48pt 纯硬件 G⁴ 对齐 OS 27 官方 7.63% 角顶点")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Light),
                                            )
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Dark),
                                            )
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Tinted),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        Disclosure::new("demo-disclosure", "macOS 27 高级储存与刻度详情 (Disclosure)", self.disclosure_open, chosen_height(25))
                            .on_toggle(move |open, _, _, cx| {
                                e_disc.update(cx, |this, cx| {
                                    this.disclosure_open = open;
                                    cx.notify();
                                });
                            })
                            .child(
                                StorageBar::new([
                                    StorageSegment::new("应用程序 240 GB", 0.24, Hsla::from(rgba(0xFF453AFF))),
                                    StorageSegment::new("文稿 180 GB", 0.19, Hsla::from(rgba(0xFF9F0AFF))),
                                    StorageSegment::new("开发者 120 GB", 0.13, Hsla::from(rgba(0x30D158FF))),
                                    StorageSegment::new("系统数据 98 GB", 0.10, Hsla::from(rgba(0x8E8E93FF))),
                                ]),
                            )
                            .child(
                                Slider::new("demo-tick-slider", tick_val)
                                    .label("刻度吸附密度 (Discrete Tick Slider)")
                                    .readout(format!("档位 {}", (tick_val * 4.0).round() as u32))
                                    .ticks(5)
                                    .on_change(move |v, _, cx| {
                                        e_tick.update(cx, |this, cx| {
                                            this.tick_density = v;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
            })
            .child(Separator::horizontal())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child({
                        let e_back = cx.entity().clone();
                        let e_fwd = cx.entity().clone();
                        let e_share = cx.entity().clone();
                        ToolbarGroup::new()
                            .height(px(26.0))
                            .child(
                                Button::new("platter-back", "后退", chosen_height(20))
                                    .ghost()
                                    .circular(true)
                                    .leading_icon(
                                        Icon::new(IconName::ChevronLeft)
                                            .size(px(12.0))
                                            .color(tokens.text.primary),
                                    )
                                    .on_click(move |_, _, cx| {
                                        e_back.update(cx, |this, cx| {
                                            this.last_action_log = "ToolbarGroup: 后退".into();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("platter-fwd", "前进", chosen_height(20))
                                    .ghost()
                                    .circular(true)
                                    .leading_icon(
                                        Icon::new(IconName::ChevronRight)
                                            .size(px(12.0))
                                            .color(tokens.text.primary),
                                    )
                                    .on_click(move |_, _, cx| {
                                        e_fwd.update(cx, |this, cx| {
                                            this.last_action_log = "ToolbarGroup: 前进".into();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("platter-share", "分享", chosen_height(20))
                                    .ghost()
                                    .on_click(move |_, _, cx| {
                                        e_share.update(cx, |this, cx| {
                                            this.last_action_log = "ToolbarGroup: 分享".into();
                                            cx.notify();
                                        });
                                    }),
                            )
                    })
                    .child(
                        SegmentedControl::new(
                            "demo-segmented",
                            [
                                SegmentItem::new("clear", "Clear"),
                                SegmentItem::new("balanced", "Balanced"),
                                SegmentItem::new("tinted", "Tinted"),
                                SegmentItem::new("solid", "Solid"),
                            ],
                            self.segmented_demo_value.clone(),
                            active_size,
                        )
                        .on_change(move |val, _, cx| {
                            let val = val.clone();
                            entity_seg.update(cx, |this, cx| {
                                this.segmented_demo_value = val.clone();
                                this.last_action_log = format!("SegmentedControl 选中: {}", val).into();
                                cx.notify();
                            });
                        }),
                    ),
            )
    }
}
