//! Focus Desk modal dialogs: new task creation and delete confirmation.

use super::*;

impl DemoApp {
    pub(super) fn render_delete_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let target = self.pending_delete_id.and_then(|id| self.tasks.iter().find(|task| task.id == id));
        let title: SharedString = target.map(|task| task.title.clone()).unwrap_or_else(|| "所选任务".into());
        let cancel = cx.entity().clone();
        let confirm = cx.entity().clone();
        let cancel_focus = self.delete_cancel_focus.clone();
        let confirm_focus = self.delete_confirm_focus.clone();
        let enter_cancel_focus = self.delete_cancel_focus.clone();
        let enter_confirm_focus = self.delete_confirm_focus.clone();
        let enter_cancel = cx.entity().clone();
        let enter_confirm = cx.entity().clone();
        let key_cancel = cx.entity().clone();
        let key_confirm = cx.entity().clone();
        let has_target = target.is_some();

        Modal::new("demo-delete-modal", self.delete_modal_handle.clone(), "删除此任务？")
            .width(px(390.0))
            .opaque_surface(true)
            .icon_symbol(IconName::Warning)
            .icon_style(AppIconStyle::Tinted)
            .backdrop_radius(self.effective_outer_radius(window, cx))
            .initial_focus(self.delete_cancel_focus.clone())
            .description("此操作会永久移除任务，无法撤销。")
            .body(
                div()
                    .id("delete-confirm-title")
                    .w_full()
                    .max_h(px(120.0))
                    .overflow_y_scroll()
                    .px(px(6.0))
                    .py(px(8.0))
                    .child(
                        div().w_full().min_w_0().whitespace_normal()
                            .text_size(tokens.typography.body)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens.text.primary)
                            .child(title),
                    ),
            )
            // Some GPUI backends route Enter to the dialog rather than to its
            // focused button. Check the actual focus handle before acting;
            // an unclaimed Enter elsewhere must not dismiss or delete.
            .on_confirm(move |window, cx| {
                if enter_cancel_focus.is_focused(window) {
                    enter_cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                } else if enter_confirm_focus.is_focused(window) && has_target {
                    enter_confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                }
                false
            })
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "tab" {
                            if has_target && cancel_focus.is_focused(window) {
                                window.focus(&confirm_focus, cx);
                            } else {
                                window.focus(&cancel_focus, cx);
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        } else if event.keystroke.key == "enter" {
                            if cancel_focus.is_focused(window) {
                                key_cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                            } else if confirm_focus.is_focused(window) && has_target {
                                key_confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        Button::new("delete-cancel", "取消", chosen_height(25))
                            .secondary()
                            .track_focus(&self.delete_cancel_focus)
                            .on_click(move |_, window, cx| {
                                cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                            }),
                    )
                    .child(
                        Button::new("delete-confirm", "删除任务", chosen_height(25))
                            .destructive()
                            .track_focus(&self.delete_confirm_focus)
                            .disabled(target.is_none())
                            .on_click(move |_, window, cx| {
                                confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                            }),
                    ),
            )
    }

    pub(super) fn render_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel_handle = self.modal_handle.clone();
        let confirm_handle = self.modal_handle.clone();
        let confirm_entity = cx.entity().clone();
        let enter_entity = cx.entity().clone();

        let mut tag_picker = div().flex().flex_row().flex_wrap().gap(px(6.0));
        for (idx, (tag, label)) in DEMO_TAGS.iter().enumerate() {
            let tag = *tag;
            let e = cx.entity().clone();
            let btn = Button::new(format!("modal-tag-{}", idx), *label, chosen_height(25))
                .leading_icon(TagDot::new(tag));
            let btn = if self.modal_tag == tag {
                btn.tinted()
            } else {
                btn.secondary()
            };
            tag_picker = tag_picker.child(btn.on_click(move |_, _, cx| {
                e.update(cx, |this, cx| {
                    this.modal_tag = tag;
                    cx.notify();
                });
            }));
        }

        Modal::new("demo-create-modal", self.modal_handle.clone(), "新建任务")
            .backdrop_radius(self.effective_outer_radius(window, cx))
            .initial_focus(self.modal_title_input.read(cx).focus_handle(cx))
            .icon_symbol(IconName::Sparkles)
            .description("输入任务标题与备注，按 Enter 键快速创建，按 Esc 键关闭。")
            .on_confirm(move |window, cx| {
                let view = enter_entity.read(cx);
                if view.modal_title_input.read(cx).is_composing() || view.modal_note_input.read(cx).is_composing() {
                    return false;
                }
                enter_entity.update(cx, |this, cx| this.create_from_modal(window, cx));
                true
            })
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        TextField::new("modal-title-field", &self.modal_title_input, chosen_height(25))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("任务标题"),
                    )
                    .child(
                        TextField::new("modal-note-field", &self.modal_note_input, chosen_height(25))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("任务备注"),
                    )
                    .child(tag_picker),
            )
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Button::new("modal-cancel-btn", "取消", chosen_height(25))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                cancel_handle.close(window, cx);
                            }),
                    )
                    .child(
                        Button::new("modal-create-btn", "创建任务", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                confirm_entity
                                    .update(cx, |this, cx| this.create_from_modal(window, cx));
                                confirm_handle.close(window, cx);
                            }),
                    ),
            )
    }
}
