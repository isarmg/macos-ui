//! Focus Desk tasks workspace: quick-add bar, task list, and detail inspector.

use super::*;

impl DemoApp {
    pub(super) fn render_tasks_workspace(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let visible = self.filtered_tasks();
        let quick_add_entity = cx.entity().clone();

        // Middle Column: Quick-add + clean spacious task list
        let mut rows = div().flex().flex_col().gap(px(4.0));
        if visible.is_empty() {
            rows = rows.child(
                div()
                    .py(px(64.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tokens.text.secondary)
                            .child("暂无匹配的任务"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(tokens.text.tertiary)
                            .child("在上方快速输入，或点击右上角「+ 新建」创建任务"),
                    ),
            );
        } else {
            for task in &visible {
                let id = task.id;
                let selected = self.selected_task_id == Some(id);
                let e_select = cx.entity().clone();
                let e_toggle = cx.entity().clone();
                let corner = tokens.corner(px(10.0));
                let row_bg = if selected {
                    tokens.control.accent_tinted_bg
                } else {
                    gpui::transparent_black()
                };
                let row_hover = if selected {
                    tokens.control.accent_tinted_bg
                } else {
                    tokens.control.fill_ghost_hover
                };
                let row_border = if selected {
                    Some((tokens.control.accent_tinted_rim, hairline))
                } else {
                    None
                };

                rows = rows.child(
                    div()
                        .id(format!("task-row-{}", id))
                        .relative()
                        .w_full()
                        .px(px(12.0))
                        .py(px(11.0))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_start()
                        .gap(px(11.0))
                        .hover(|s| s)
                        .child(interactive_continuous_layer(
                            corner, row_bg, row_hover, false, row_border, None,
                        ))
                        .on_click(move |_, _, cx| {
                            e_select.update(cx, |this, cx| {
                                if this.selected_task_id != Some(id) {
                                    this.selected_task_id = Some(id);
                                    this.inspector_scroll.set_offset(point(px(0.0), px(0.0)));
                                    cx.notify();
                                }
                            });
                        })
                        .child(
                            div()
                                .relative()
                                .h(px(20.0))
                                .flex()
                                .items_center()
                                .child(
                                    Checkbox::new(
                                        format!("task-check-{}", id),
                                        if task.completed {
                                            CheckboxState::Checked
                                        } else {
                                            CheckboxState::Unchecked
                                        },
                                    )
                                    .on_change(move |_, _, _, cx| {
                                        e_toggle.update(cx, |this, cx| this.toggle_completed(id, cx));
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .h(px(20.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(7.0))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .line_height(px(18.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if task.completed {
                                                    tokens.text.secondary
                                                } else {
                                                    tokens.text.primary
                                                })
                                                .child(task_preview(task.title.as_ref())),
                                        )
                                        .when(task.pinned, |row| {
                                            row.child(div().flex_shrink_0().child(Badge::new("置顶", chosen_height(20)).accent()))
                                        })
                                        .when(task.completed, |row| {
                                            row.child(div().flex_shrink_0().child(Badge::new("已完成", chosen_height(20)).success()))
                                        }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .line_clamp(2)
                                        .overflow_hidden()
                                        .text_size(px(12.0))
                                        .line_height(px(17.0))
                                        .text_color(tokens.text.secondary)
                                        .child(task_preview(task.note.as_ref())),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .h(px(20.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .flex_shrink_0()
                                .child(TagDot::new(task.tag))
                                .child(
                                    div()
                                        .w(px(32.0))
                                        .text_right()
                                        .text_size(px(11.0))
                                        .line_height(px(14.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(tokens.text.secondary)
                                        .child(format!("{:.0}%", task.progress * 100.0)),
                                ),
                        ),
                );
            }
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let task_list_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            // Inline Quick-Add Strip
            .child(
                div()
                    .px(px(16.0))
                    .py(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child({
                        let quick_enter_entity = cx.entity().clone();
                        div()
                            .flex_1()
                            .min_w_0()
                            .on_key_down(move |event, window, cx| {
                                if event.keystroke.key == "enter"
                                    && !quick_enter_entity.read(cx).quick_add_input.read(cx).is_composing()
                                {
                                    window.prevent_default();
                                    cx.stop_propagation();
                                    quick_enter_entity.update(cx, |this, cx| {
                                        this.quick_add_from_input(window, cx);
                                    });
                                }
                            })
                            .child(
                                TextField::new("quick-add-field", &self.quick_add_input, chosen_height(25))
                                    .capsule(true)
                                    .clearable(true)
                                    .clear_accessibility_label("清除文本")
                                    .accessibility_label("快速添加任务"),
                            )
                    })
                    .child(
                        Button::new("quick-add-btn", "添加", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                quick_add_entity.update(cx, |this, cx| {
                                    this.quick_add_from_input(window, cx);
                                });
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
            // Scrollable list with macOS 27 top soft scroll-edge fade
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("tasks-list-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.list_scroll)
                            .p(px(12.0))
                            .child(rows),
                    )
                    .when(
                        is_floating && f32::from(self.list_scroll.offset().y) < -1.0,
                        |el| el.child(scroll_edge_overlay(&tokens, px(12.0))),
                    )
                    .child(OverlayScrollbar::vertical(&self.list_scroll).id("tasks-list-scrollbar")),
            );

        // Right Column: macOS Inspector Panel (resolve against visible filtered tasks)
        let selected_task = self
            .selected_task_id
            .and_then(|id| visible.iter().find(|t| t.id == id))
            .copied()
            .cloned();

        let outer_spec = tokens.corner(self.effective_outer_radius(window, cx));
        let inspector_pane = div()
            .relative()
            .w(px(300.0))
            .h_full()
            .flex_shrink_0()
            .child(g4_corners_fill_layer(
                outer_spec,
                tokens.surface.l1_content,
                false,
                false,
                true,
                false,
            ))
            .child(
                div()
                    .relative()
                    .size_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(if let Some(task) = selected_task {
                let id = task.id;
                let e_done = cx.entity().clone();
                let e_pin = cx.entity().clone();
                let e_prog = cx.entity().clone();
                let e_del = cx.entity().clone();

                let dot_d = grid.snap_even(px(20.0));
                let inner_d = grid.snap_even(px(7.0));
                let mut tag_dots = div().flex().flex_row().items_center().gap(px(10.0));
                for (idx, (tag, _)) in DEMO_TAGS.iter().enumerate() {
                    let tag = *tag;
                    let active = task.tag == tag;
                    let e_tag = cx.entity().clone();
                    let color = tag.color();
                    tag_dots = tag_dots.child(
                        div()
                            .id(format!("insp-dot-{}", idx))
                            .relative()
                            .w(dot_d)
                            .h(dot_d)
                            .rounded(dot_d * 0.5)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(continuous_layer(
                                ContinuousCornerSpec::circle(dot_d),
                                Some(color),
                                Some((Hsla::from(rgba(0x00000020)), hairline)),
                                None,
                            ))
                            .on_click(move |_, _, cx| {
                                e_tag.update(cx, |this, cx| {
                                    if let Some(t) = this.tasks.iter_mut().find(|t| t.id == id) {
                                        t.tag = tag;
                                        cx.notify();
                                    }
                                });
                            })
                            .when(active, |dot| {
                                dot.child(
                                    div()
                                        .relative()
                                        .w(inner_d)
                                        .h(inner_d)
                                        .child(continuous_layer(
                                            ContinuousCornerSpec::circle(inner_d),
                                            Some(gpui::white()),
                                            None,
                                            None,
                                        )),
                                )
                            }),
                    );
                }

                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    // Inspector header and action footer remain fixed while detail content scrolls.
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("任务检视器"),
                            )
                            .child(Badge::new(tag_label(task.tag), chosen_height(20)).accent()),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .child(
                                div()
                                    .id("inspector-detail-scroll")
                                    .size_full()
                                    .pr(px(12.0))
                                    .overflow_y_scroll()
                                    .track_scroll(&self.inspector_scroll)
                                    .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(14.0))
                    // Title + Note: clear Apple HIG Title3 (16px Bold) -> Body (13px / 19px leading) hierarchy.
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .text_size(px(16.0))
                                    .line_height(px(22.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(tokens.text.primary)
                                    .child(task.title.clone()),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .text_size(px(13.0))
                                    .line_height(px(19.0))
                                    .text_color(tokens.text.secondary)
                                    .child(task.note.clone()),
                            ),
                    )
                    // Grouped settings card
                    .child(
                        l1_card(&tokens, grid)
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(tokens.text.primary)
                                            .child("已完成"),
                                    )
                                    .child(
                                        Switch::new(format!("insp-done-sw-{}", id), task.completed)
                                            .compact(true)
                                            .on_change(move |_, _, _, cx| {
                                                e_done.update(cx, |this, cx| {
                                                    this.toggle_completed(id, cx);
                                                });
                                            }),
                                    ),
                            )
                            .child(Separator::horizontal())
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(tokens.text.primary)
                                            .child("置顶任务"),
                                    )
                                    .child(
                                        Switch::new(format!("insp-pin-sw-{}", id), task.pinned)
                                            .compact(true)
                                            .on_change(move |checked, _, _, cx| {
                                                e_pin.update(cx, |this, cx| {
                                                    if let Some(t) =
                                                        this.tasks.iter_mut().find(|t| t.id == id)
                                                    {
                                                        t.pinned = checked;
                                                        cx.notify();
                                                    }
                                                });
                                            }),
                                    ),
                            )
                            .child(Separator::horizontal())
                            .child(
                                Slider::new("insp-progress-slider", task.progress)
                                    .label("执行进度")
                                    .readout(format!("{:.0}%", task.progress * 100.0))
                                    .ticks(5)
                                    .on_change(move |val, _, cx| {
                                        e_prog.update(cx, |this, cx| {
                                            if let Some(t) =
                                                this.tasks.iter_mut().find(|t| t.id == id)
                                            {
                                                t.progress = val;
                                                t.completed = val >= 0.99;
                                                cx.notify();
                                            }
                                        });
                                    }),
                            ),
                    )
                    // Finder tag color card
                    .child(
                        l1_card(&tokens, grid)
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .line_height(px(18.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(tokens.text.primary)
                                            .child("标签颜色"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .line_height(px(16.0))
                                            .text_color(tokens.text.secondary)
                                            .child(tag_label(task.tag)),
                                    ),
                            )
                            .child(tag_dots),
                    )
                                    ),
                            )
                            .child(
                                OverlayScrollbar::vertical(&self.inspector_scroll)
                                    .id("inspector-scrollbar")
                                    .mode(OverlayScrollbarMode::Always),
                            ),
                    )
                    // Keep routine inspection quiet. The red filled action belongs only
                    // in the explicit confirmation sheet, not across the whole panel.
                    .child(
                        div()
                            .pt(px(6.0))
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .child(
                                Button::new("insp-delete", "删除任务…", chosen_height(25))
                                    .destructive_quiet()
                                    .on_click(move |_, window, cx| {
                                        e_del.update(cx, |this, cx| this.request_delete(id, window, cx));
                                    }),
                            ),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.5))
                    .text_color(tokens.text.secondary)
                    .child("选择左侧任务以查看详情")
                    .into_any_element()
            }),
            );

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row()
            .child(task_list_pane)
            .child(div().w(hairline).h_full().bg(tokens.border.hairline))
            .child(inspector_pane)
    }
}
