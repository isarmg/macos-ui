//! Gallery Overlays section: popovers, menus, modals, sheets, save dialog, and command palette.

use super::*;

impl GalleryApp {
    pub(super) fn render_overlays_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let modal_handle = self.modal_handle.clone();
        let sheet_handle = self.sheet_handle.clone();
        let stacked_handle = self.stacked_alert_handle.clone();
        let save_handle = self.save_dialog_handle.clone();
        let entity_pop = cx.entity().clone();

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
                    .child("Popover, Modal & ToastBanner · L2 悬浮层、锚定防溢出与焦点陷阱"),
            )
            .when(self.show_toast, |card| {
                let e_toast = cx.entity().clone();
                let e_act = cx.entity().clone();
                card.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap(px(14.0))
                        .child(
                            div().w(px(350.0)).child(
                                NotificationStack::new("demo-notif-stack")
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-banner",
                                            "GPUI macOS 27 Kit",
                                            "已同步 Liquid Glass 控件库、G⁴ 连续圆角与可操作通知栈。",
                                        )
                                        .action(
                                            ToastAction::new("查看详情", move |_, cx| {
                                                e_act.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "点击通知操作按钮：查看详情".into();
                                                    cx.notify();
                                                });
                                            })
                                            .primary(),
                                        )
                                        .on_dismiss(move |_, cx| {
                                            e_toast.update(cx, |this, cx| {
                                                this.show_toast = false;
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-2",
                                            "编译完成",
                                            "全工作区单元测试与 Clippy 零警告通过。",
                                        )
                                        .icon(IconName::CheckCircle)
                                        .icon_style(AppIconStyle::Dark)
                                        .timestamp("1 分钟前"),
                                    )
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-3",
                                            "资产同步",
                                            "已加载 48 枚矢量 SF 风格图标与 OS 27 多层图标。",
                                        )
                                        .icon(IconName::Folder)
                                        .icon_style(AppIconStyle::Tinted)
                                        .timestamp("3 分钟前"),
                                    ),
                            ),
                        )
                        .child({
                            let e_hud_close = cx.entity().clone();
                            let e_hud_snap = cx.entity().clone();
                            let hud_snap = self.hud_snap_enabled;
                            UtilityPanel::new("检视器 HUD (Utility Panel)")
                                .id("gallery-hud-panel")
                                .width(px(264.0))
                                .on_close(move |_, cx| {
                                    e_hud_close.update(cx, |this, cx| {
                                        this.show_toast = false;
                                        this.last_action_log = "关闭检视器 HUD 预览面板".into();
                                        cx.notify();
                                    });
                                })
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption)
                                        .text_color(tokens.text.secondary)
                                        .child("28pt 紧凑标题栏 + 10pt 小号红绿灯，适合浮动属性检查器与工具面板。"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(tokens.typography.caption)
                                                .text_color(tokens.text.primary)
                                                .child("实时网格吸附"),
                                        )
                                        .child(
                                            Switch::new("hud-snap-sw", hud_snap)
                                                .control_size(ControlSize::Small)
                                                .on_change(move |next, _, _, cx| {
                                                    e_hud_snap.update(cx, |this, cx| {
                                                        this.hud_snap_enabled = next;
                                                        this.last_action_log = format!(
                                                            "检视器 HUD 实时网格吸附: {}",
                                                            if next { "开" } else { "关" }
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                )
                        }),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        Popover::new("demo-popover")
                            .anchor(PopoverAnchor::BottomLeft)
                            .arrow(true)
                            .trigger(
                                Button::new("demo-popover-btn", "带箭头 L2 Popover ▾", chosen_height(25))
                                    .secondary(),
                            )
                            .content(move |pop_state, _window, cx| {
                                let pop_entity = cx.entity().clone();
                                let e = entity_pop.clone();
                                let _ = pop_state;
                                div()
                                    .w(px(260.0))
                                    .p(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("L2 锚定弹出层"),
                                    )
                                    .child(
                                        div()
                                            .text_size(cx.theme_tokens().typography.body_sm)
                                            .text_color(cx.theme_tokens().text.secondary)
                                            .child("复用 gpui-base 视口防溢出翻转、Esc 关闭与焦点恢复；采用纯硬件 G⁴ 单像素细线轮廓与柔和投影。"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .justify_end()
                                            .child(
                                                Button::new("pop-close-btn", "知道了", chosen_height(20))
                                                    .primary()
                                                    .on_click(move |_, window, cx| {
                                                        pop_entity.update(cx, |s, cx| {
                                                            s.dismiss(window, cx);
                                                        });
                                                        e.update(cx, |this, cx| {
                                                            this.last_action_log =
                                                                "已关闭 Popover 并恢复焦点".into();
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    )
                            }),
                    )
                    .child(
                        Popover::new("demo-nsmenu-popover")
                            .menu_style()
                            .track_focus(&self.demo_menu_focus)
                            .anchor(PopoverAnchor::BottomLeft)
                            .trigger(
                                Button::new("demo-nsmenu-btn", "打开 macOS 27 菜单 ▾", chosen_height(25))
                                    .tinted(),
                            )
                            .content({
                                let e_menu = cx.entity().clone();
                                let menu_focus = self.demo_menu_focus.clone();
                                move |_, _, cx| {
                                    let pop_e = cx.entity().clone();
                                    let p1 = pop_e.clone();
                                    let p2 = pop_e.clone();
                                    let p3 = pop_e.clone();
                                    let p4 = pop_e.clone();
                                    let p5 = pop_e.clone();
                                    let e1 = e_menu.clone();
                                    let e2 = e_menu.clone();
                                    let e3 = e_menu.clone();
                                    let e4 = e_menu.clone();
                                    let e5 = e_menu.clone();
                                    let platform = PlatformContext::global(cx);
                                    let sc_open = platform
                                        .format_display_shortcut(&LogicalShortcut::primary("o"));
                                    let sc_copy = platform.format_display_shortcut(
                                        &LogicalShortcut::new(
                                            &[LogicalModifier::Secondary, LogicalModifier::Primary],
                                            "c",
                                        ),
                                    );
                                    let sc_del = platform.format_display_shortcut(
                                        &LogicalShortcut::primary("backspace"),
                                    );
                                    MenuList::new()
                                        .keyboard_navigation("demo-menu-selection", &menu_focus)
                                        .min_width(px(220.0))
                                        .header("文档操作")
                                        .item(
                                            MenuItem::new("m-open", "打开文件")
                                                .checked(true)
                                                .shortcut(sc_open)
                                                .on_select(move |w, cx| {
                                                    p1.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e1.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 打开文件".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(
                                            MenuItem::new("m-grid", "显示参考网格（混合态）")
                                                .mixed(true)
                                                .on_select(move |w, cx| {
                                                    p4.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e4.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 切换混合态网格".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(
                                            MenuItem::new("m-copy", "复制路径")
                                                .shortcut(sc_copy)
                                                .on_select(move |w, cx| {
                                                    p2.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e2.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 复制路径".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(MenuItem::submenu(
                                            "m-export-sub",
                                            "导出为",
                                            vec![
                                                MenuEntry::Item({
                                                    let p_png = p5.clone();
                                                    let e_png = e5.clone();
                                                    MenuItem::new("m-exp-png", "超清 PNG (2×)")
                                                        .checked(true)
                                                        .on_select(move |w, cx| {
                                                            p_png.update(cx, |s, cx| s.dismiss(w, cx));
                                                            e_png.update(cx, |this, cx| {
                                                                this.last_action_log =
                                                                    "子菜单: 导出为超清 PNG".into();
                                                                cx.notify();
                                                            });
                                                        })
                                                }),
                                                MenuEntry::Item({
                                                    let p_svg = p5.clone();
                                                    let e_svg = e5.clone();
                                                    MenuItem::new("m-exp-svg", "矢量 SVG").on_select(
                                                        move |w, cx| {
                                                            p_svg.update(cx, |s, cx| s.dismiss(w, cx));
                                                            e_svg.update(cx, |this, cx| {
                                                                this.last_action_log =
                                                                    "子菜单: 导出为矢量 SVG".into();
                                                                cx.notify();
                                                            });
                                                        },
                                                    )
                                                }),
                                                MenuEntry::Separator,
                                                MenuEntry::Item({
                                                    let p_pdf = p5.clone();
                                                    let e_pdf = e5.clone();
                                                    MenuItem::new("m-exp-pdf", "印刷 PDF").on_select(
                                                        move |w, cx| {
                                                            p_pdf.update(cx, |s, cx| s.dismiss(w, cx));
                                                            e_pdf.update(cx, |this, cx| {
                                                                this.last_action_log =
                                                                    "子菜单: 导出为印刷 PDF".into();
                                                                cx.notify();
                                                            });
                                                        },
                                                    )
                                                }),
                                            ],
                                        ))
                                        .separator()
                                        .header("危险操作")
                                        .item(
                                            MenuItem::new("m-del", "移到废纸篓")
                                                .destructive()
                                                .shortcut(sc_del)
                                                .on_select(move |w, cx| {
                                                    p3.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e3.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 移到废纸篓".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                }
                            }),
                    )
                    .child(
                        Button::new("demo-open-modal", "打开 Modal 模态框…", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                modal_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-sheet", "Window Sheet ▾", chosen_height(25))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                sheet_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-stacked", "Stacked Alert…", chosen_height(25))
                            .destructive_tinted()
                            .on_click(move |_, window, cx| {
                                stacked_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-save", "Save Dialog…", chosen_height(25))
                            .tinted()
                            .on_click(move |_, window, cx| {
                                save_handle.open(window, cx);
                            }),
                    )
                    .child({
                        let platform = PlatformContext::global(cx);
                        let sc_i = platform.format_display_shortcut(&LogicalShortcut::primary("i"));
                        div()
                            .id("demo-tooltip-trigger")
                            .tooltip(Tooltip::builder_with_shortcut(
                                "macOS 27 Tooltip（悬浮提示）",
                                sc_i,
                            ))
                            .child(
                                Button::new("demo-tooltip-btn", "悬浮查看 Tooltip", chosen_height(25))
                                    .glass(),
                            )
                    }),
            )
            .child({
                let platform = PlatformContext::global(cx);
                let sc_k = platform.format_display_shortcut(&LogicalShortcut::primary("k"));
                GroupBox::new()
                    .title("macOS 27 GroupBox & Tooltip 预览")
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
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("官方 macOS 27 GroupBox 采用 3% 半透明凹槽、10pt G⁴ 圆角与 1px 物理细线。"),
                            )
                            .child(Tooltip::new("macOS 27 Tooltip").shortcut(sc_k)),
                    )
            })
            .child({
                let e_ctx1 = cx.entity().clone();
                let e_ctx2 = cx.entity().clone();
                let e_acc = cx.entity().clone();
                let acc_open = self.accordion_open.clone();
                let ctx_spec = tokens.corner(tokens.radius.card);
                let hairline = grid.hairline();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        ContextMenu::new(
                            "demo-context-menu",
                            div()
                                .relative()
                                .w_full()
                                .px(px(14.0))
                                .py(px(12.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(continuous_layer(
                                    ctx_spec,
                                    Some(tokens.surface.l1_subtle),
                                    Some((tokens.border.hairline, hairline)),
                                    None,
                                ))
                                .child(
                                    div()
                                        .relative()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            SvgIcon::from_path_data(
                                                "M12 2 L15 9 L22 12 L15 15 L12 22 L9 15 L2 12 L9 9 Z",
                                                24.0,
                                            )
                                            .size(px(16.0))
                                            .color(tokens.control.accent_tinted_text),
                                        )
                                        .child(
                                            div()
                                                .text_size(tokens.typography.body_sm)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(tokens.text.primary)
                                                .child("ContextMenu + SvgIcon 交互区：在此区域点击鼠标右键打开 L2 菜单"),
                                        ),
                                )
                                .child(
                                    div()
                                        .relative()
                                        .text_size(tokens.typography.caption1)
                                        .text_color(tokens.text.tertiary)
                                        .child("右键点击"),
                                ),
                        )
                        .menu(move |_, cx| {
                            let c1 = e_ctx1.clone();
                            let c2 = e_ctx2.clone();
                            let sc_copy = PlatformContext::global(cx)
                                .format_display_shortcut(&LogicalShortcut::primary("c"));
                            vec![
                                MenuEntry::Item(
                                    MenuItem::new("ctx-copy", "复制 G⁴ 曲率参数")
                                        .shortcut(sc_copy)
                                        .on_select(move |_, cx| {
                                            c1.update(cx, |this, cx| {
                                                this.last_action_log =
                                                    "ContextMenu: 已复制 G⁴ 曲率参数".into();
                                                cx.notify();
                                            });
                                        }),
                                ),
                                MenuEntry::Separator,
                                MenuEntry::Item(
                                    MenuItem::new("ctx-reset", "重置默认视图")
                                        .destructive()
                                        .on_select(move |_, cx| {
                                            c2.update(cx, |this, cx| {
                                                this.last_action_log =
                                                    "ContextMenu: 已重置默认视图".into();
                                                cx.notify();
                                            });
                                        }),
                                ),
                            ]
                        }),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                Banner::new("Banner 信息提示 · 已启用全局 UiLocale 与自定义品牌色")
                                    .description("支持 Info / Success / Warning / Destructive 四套语义样式，深浅模式自动对齐。")
                                    .info(),
                            )
                            .child(
                                Banner::new("构建与视觉校验已全部通过")
                                    .success(),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(12.0))
                            .child(
                                div().flex_1().min_w(px(240.0)).child(
                                    l1_card(&tokens, grid).child(
                                        EmptyState::new()
                                            .icon(IconName::Inbox)
                                            .title("EmptyState 空状态占位")
                                            .description("当搜索过滤无结果或列表尚未载入数据时展示。"),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(240.0)).child(
                                    l1_card(&tokens, grid)
                                        .p(px(14.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .text_size(tokens.typography.caption)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(tokens.text.secondary)
                                                .child("Skeleton 骨架加载占位"),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.0))
                                                .child(Skeleton::circle(px(34.0)))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(6.0))
                                                        .child(Skeleton::line(px(12.0)).width(px(120.0)))
                                                        .child(Skeleton::line(px(10.0))),
                                                ),
                                        )
                                        .child(Skeleton::line(px(10.0)))
                                        .child(Skeleton::line(px(10.0)).width(px(160.0))),
                                ),
                            ),
                    )
                    .child(
                        Accordion::new(
                            "demo-accordion",
                            [
                                AccordionItem::new(
                                    "acc-arch",
                                    "Accordion 折叠手风琴 · 通用组件库扩展能力",
                                    acc_open.contains("acc-arch"),
                                    div()
                                        .text_size(tokens.typography.body_sm)
                                        .text_color(tokens.text.secondary)
                                        .child("已内置 CommandPalette、ContextMenu、VirtualList、增强 TableView、TreeView、DatePicker、MultiSelect、NumberField、SvgIcon 与 UiLocale。"),
                                )
                                .subtitle("P0–P2"),
                                AccordionItem::new(
                                    "acc-theme",
                                    "主题与国际化 · Custom Accent & Locale",
                                    acc_open.contains("acc-theme"),
                                    div()
                                        .text_size(tokens.typography.body_sm)
                                        .text_color(tokens.text.secondary)
                                        .child("支持任意自定义品牌主色（AccentColor::custom_hex）与中英文全局文案热切换。"),
                                )
                                .subtitle("i18n"),
                            ],
                        )
                        .on_toggle(move |id, open, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                if open {
                                    this.accordion_open.insert(id);
                                } else {
                                    this.accordion_open.remove(&id);
                                }
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        l1_card(&tokens, grid)
                            .w_full()
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("MarkdownView & CodeBlock · 富文档渲染 + 语法高亮 + 一键复制"),
                            )
                            .child(MarkdownView::new(
                                "demo-markdown-view",
                                "### macOS 27 通用桌面 UI 套件\n支持 **纯硬件 G⁴ 连续曲率**、内联 `CodeBlock` 一键复制与 `open_mac_window` 启动器：\n- 已集成 **DateRangePicker** / **TimePicker** / 可搜索 **MultiSelect**\n- 支持 **TabBar** / **TreeView** 拖拽与 **ImageWell** 系统文件拖放\n> 零额外依赖，原生编译到单文件可执行程序。\n```rust\n// 一行创建透明无边框 G⁴ 窗口\nlet handle = open_mac_window(MacWindowConfig::default(), cx, |w, cx| App::new(w, cx));\n```",
                            ))
                            .child(
                                CodeBlock::new(
                                    "demo-code-block",
                                    "pub fn validate(name: &str, budget: f64) -> FormValidator {\n    FormValidator::new()\n        .required(\"name\", name, \"名称必填\")\n        .number_range(\"budget\", budget, 0.0, 50000.0, \"预算超限\")\n}",
                                )
                                .language("rust"),
                            ),
                    )
            })
    }

    fn create_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.modal_input.read(cx).value();
        let title = match raw.trim() {
            "" => "未命名新建文档",
            name => name,
        };
        self.state.dispatch(AppCommand::CreateDocument {
            title: title.into(),
            tag: "New".into(),
        });
        self.modal_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.last_action_log = format!("已创建条目: {}", title).into();
        cx.notify();
    }

    pub(super) fn render_modal(&self, outer_radius: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel_handle = self.modal_handle.clone();
        let confirm_handle = self.modal_handle.clone();
        let keyboard_entity = cx.entity();
        let entity = cx.entity().clone();

        Modal::new("gallery-create-modal", self.modal_handle.clone(), "新建验收条目")
            .backdrop_radius(outer_radius)
            .initial_focus(self.modal_input.read(cx).focus_handle(cx))
            .on_confirm(move |window, cx| {
                if keyboard_entity.read(cx).modal_input.read(cx).is_composing() {
                    return false;
                }
                keyboard_entity.update(cx, |this, cx| this.create_document(window, cx));
                true
            })
            .icon_symbol(IconName::Sparkles)
            .description("本模态框基于 gpui-base::Dialog（内置焦点陷阱、Esc 关闭、遮罩点击关闭），采用 macOS 27 26pt 纯硬件 G⁴ 同心液态玻璃。")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        TextField::new("modal-doc-title", &self.modal_input, chosen_height(30))
                            .clearable(true)
                            .accessibility_label("条目名称"),
                    ),
            )
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Button::new("modal-cancel", "取消", chosen_height(30))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                cancel_handle.close(window, cx);
                            }),
                    )
                    .child(
                        Button::new("modal-confirm", "创建条目", chosen_height(30))
                            .primary()
                            .on_click(move |_, window, cx| {
                                entity.update(cx, |this, cx| this.create_document(window, cx));
                                confirm_handle.close(window, cx);
                            }),
                    ),
            )
    }

    pub(super) fn render_sheet_modal(&self, outer_radius: Pixels, _cx: &mut Context<Self>) -> impl IntoElement {
        let close_handle = self.sheet_handle.clone();
        Modal::new("gallery-window-sheet", self.sheet_handle.clone(), "窗口工作表 (Window Sheet)")
            .backdrop_radius(outer_radius)
            .sheet(true)
            .icon_symbol(IconName::Folder)
            .icon_style(AppIconStyle::Dark)
            .description("遵循 Apple macOS 27 窗口顶部滑入式 Sheet 呈现，适用于文档级设置与导入导出。")
            .footer(
                Button::new("sheet-done", "完成", chosen_height(30))
                    .primary()
                    .on_click(move |_, window, cx| {
                        close_handle.close(window, cx);
                    }),
            )
    }

    pub(super) fn render_stacked_alert(
        &self,
        outer_radius: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cancel_handle = self.stacked_alert_handle.clone();
        let confirm_handle = self.stacked_alert_handle.clone();
        Modal::new(
            "gallery-stacked-alert",
            self.stacked_alert_handle.clone(),
            "要重置工作区布局吗？",
        )
        .backdrop_radius(outer_radius)
        .width(px(310.0))
        .opaque_surface(true)
        .stacked_footer(true)
        .icon_symbol(IconName::Warning)
        .icon_style(AppIconStyle::Tinted)
        .description("Apple 27 Stacked Alert 采用全宽纵向堆叠按钮，适合三选一或高风险确认场景。")
        .footer(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    Button::new("stacked-reset", "重置为默认布局", chosen_height(30))
                        .destructive()
                        .full_width(true)
                        .on_click({
                            let e_reset = cx.entity().clone();
                            move |_, window, cx| {
                                confirm_handle.close(window, cx);
                                e_reset.update(cx, |this, cx| {
                                    this.sidebar_style = SidebarStyle::Floating;
                                    this.split_pane_width = px(280.0);
                                    this.table_date_col_w = px(96.0);
                                    this.table_size_col_w = px(72.0);
                                    this.multi_pane_ratios = vec![0.28, 0.44, 0.28];
                                    this.state.preferences.sidebar_visible = true;
                                    this.last_action_log = "已重置工作区为默认布局".into();
                                    cx.notify();
                                });
                            }
                        }),
                )
                .child(
                    Button::new("stacked-cancel", "取消", chosen_height(30))
                        .secondary()
                        .full_width(true)
                        .on_click(move |_, window, cx| {
                            cancel_handle.close(window, cx);
                        }),
                ),
        )
    }

    pub(super) fn render_save_dialog(&self, outer_radius: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let e_loc = cx.entity().clone();
        let e_save = cx.entity().clone();
        SaveDialog::new(
            "gallery-save-dialog",
            self.save_dialog_handle.clone(),
            &self.save_filename_input,
            [
                PopUpOption::new("desktop", "桌面 (Desktop)"),
                PopUpOption::new("documents", "文稿 (Documents)"),
                PopUpOption::new("icloud", "iCloud 云盘"),
            ],
            self.save_location.clone(),
        )
        .backdrop_radius(outer_radius)
        .on_location_change(move |loc, _, cx| {
            e_loc.update(cx, |this, cx| {
                this.save_location = loc;
                cx.notify();
            });
        })
        .on_save(move |name, loc, _, cx| {
            e_save.update(cx, |this, cx| {
                this.last_action_log = format!("SaveDialog 已存储: {} → {}", name, loc).into();
                cx.notify();
            });
        })
    }

    pub(super) fn render_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let e_cp_close = cx.entity().clone();
        let e_cp_dark = cx.entity().clone();
        let e_cp_light = cx.entity().clone();
        let e_cp_teal = cx.entity().clone();
        let e_cp_en = cx.entity().clone();
        let e_cp_zh = cx.entity().clone();
        let e_cp_list = cx.entity().clone();
        CommandPalette::new(
            "gallery-cmd-palette",
            self.command_palette_open,
            &self.command_input,
            [
                CommandItem::new("cmd-dark", "切换深色外观")
                    .subtitle("采用半透明着色色块与碳黑表面")
                    .category("外观")
                    .keywords("dark mode theme")
                    .icon(IconName::Moon)
                    .on_run(move |window, cx| {
                        e_cp_dark.update(cx, |this, cx| {
                            this.set_appearance(AppearancePreference::Dark, window, cx);
                        });
                    }),
                CommandItem::new("cmd-light", "切换浅色外观")
                    .subtitle("还原纯净浅灰与高对比控件")
                    .category("外观")
                    .keywords("light mode theme")
                    .icon(IconName::Sun)
                    .on_run(move |window, cx| {
                        e_cp_light.update(cx, |this, cx| {
                            this.set_appearance(AppearancePreference::Light, window, cx);
                        });
                    }),
                CommandItem::new("cmd-teal", "应用自定义品牌色：青色 (#00C7BE)")
                    .category("主题")
                    .keywords("custom accent brand teal")
                    .icon(IconName::Sparkles)
                    .on_run(move |_, cx| {
                        e_cp_teal.update(cx, |this, cx| {
                            cx.update_global::<ThemeState, _>(|t, cx| {
                                t.set_custom_accent(0x00C7BE, cx);
                            });
                            this.last_action_log = "CommandPalette: 已切换自定义青色".into();
                            cx.notify();
                        });
                    }),
                CommandItem::new("cmd-locale-en", "Switch Locale to English (en-US)")
                    .category("国际化")
                    .keywords("locale i18n english")
                    .icon(IconName::Gear)
                    .on_run(move |_, cx| {
                        e_cp_en.update(cx, |this, cx| {
                            cx.update_global::<ThemeState, _>(|t, cx| {
                                t.set_locale(UiLocale::en_us(), cx);
                            });
                            this.last_action_log = "Locale switched to en-US".into();
                            cx.notify();
                        });
                    }),
                CommandItem::new("cmd-locale-zh", "切换界面语言为简体中文 (zh-CN)")
                    .category("国际化")
                    .keywords("locale i18n chinese")
                    .icon(IconName::Gear)
                    .on_run(move |_, cx| {
                        e_cp_zh.update(cx, |this, cx| {
                            cx.update_global::<ThemeState, _>(|t, cx| {
                                t.set_locale(UiLocale::zh_cn(), cx);
                            });
                            this.last_action_log = "界面语言已切换为 zh-CN".into();
                            cx.notify();
                        });
                    }),
                CommandItem::new("cmd-goto-list", "跳转到 List & Scroll（虚拟化表格与树）")
                    .category("导航")
                    .keywords("table virtual list tree breadcrumb pagination")
                    .icon(IconName::Folder)
                    .on_run(move |_, cx| {
                        e_cp_list.update(cx, |this, cx| {
                            this.state.dispatch(AppCommand::SelectSection(SidebarSection::ListsAndScroll));
                            cx.notify();
                        });
                    }),
            ],
        )
        .on_close(move |window, cx| {
            e_cp_close.update(cx, |this, cx| {
                this.command_palette_open = false;
                this.command_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                cx.notify();
            });
        })
    }
}
