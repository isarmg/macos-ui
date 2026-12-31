//! Gallery Inputs & IME section: text fields, secure fields, multi-select, tokens, and dates.

use super::*;

impl GalleryApp {
    pub(super) fn render_inputs_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();
        let current_ime_text = self.ime_input.read(cx).value();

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
                    .child("TextField · 中文 IME 候选框与中英文无衬线回退"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("点击下方输入框并切换微软拼音 / 搜狗输入法，检查 100%/125%/150% DPI 下候选框是否紧贴光标："),
                    )
                    .child(
                        TextField::new("ime-test-field", &self.ime_input, chosen_height(30))
                            .clearable(true)
                            .accessibility_label("中文 IME 测试输入框"),
                    )
                    .child({
                        let e_cb = cx.entity().clone();
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div().flex_1().min_w_0().child(
                                    TextField::new("demo-search-field", &self.demo_search_input, chosen_height(25))
                                        .search()
                                        .accessibility_label("搜索框"),
                                ),
                            )
                            .child(
                                div().flex_1().min_w_0().child(
                                    ComboBox::new(
                                        "demo-combo-box",
                                        &self.combo_input,
                                        [
                                            "SF Pro / PingFang SC".into(),
                                            "SF Pro Display / PingFang SC".into(),
                                            "SF Mono / PingFang SC".into(),
                                        ],
                                        chosen_height(25),
                                    )
                                    .on_select(move |val, _, cx| {
                                        e_cb.update(cx, |this, cx| {
                                            this.last_action_log =
                                                format!("ComboBox 选中: {}", val).into();
                                            cx.notify();
                                        });
                                    }),
                                ),
                            )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_start()
                            .gap(px(10.0))
                            .child(
                                div().flex_1().min_w(px(220.0)).child(
                                    SecureField::new("demo-secure-field", &self.secure_input, chosen_height(25))
                                        .accessibility_label("安全密钥输入框"),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(220.0)).child(
                                    TextField::new("demo-error-field", &self.error_input, chosen_height(25))
                                        .error("示例校验提示：名称不能包含特殊路径字符"),
                                ),
                            ),
                    )
                    .child(
                        TextArea::new("demo-textarea", &self.textarea_input)
                            .min_height(px(76.0))
                            .accessibility_label("多行文本域"),
                    )
                    .child({
                        let e_tok = cx.entity().clone();
                        let e_tok_add = cx.entity().clone();
                        TokenField::new("demo-token-field", self.token_chips.clone(), chosen_height(20))
                            .placeholder("输入新标签回车添加，Backspace 删除末尾…")
                            .editable(&self.token_input, move |new_tok, _, cx| {
                                e_tok_add.update(cx, |this, cx| {
                                    this.token_chips.push(new_tok.clone());
                                    this.last_action_log = format!("新增 Token: {}", new_tok).into();
                                    cx.notify();
                                });
                            })
                            .on_remove(move |idx, _, cx| {
                                e_tok.update(cx, |this, cx| {
                                    if idx < this.token_chips.len() {
                                        let removed = this.token_chips.remove(idx);
                                        this.last_action_log = format!("移除 Token: {}", removed).into();
                                        cx.notify();
                                    }
                                });
                            })
                    })
                    .child(Separator::horizontal())
                    .child({
                        let e_date = cx.entity().clone();
                        let e_rng = cx.entity().clone();
                        let e_time = cx.entity().clone();
                        let e_ms = cx.entity().clone();
                        let e_num1 = cx.entity().clone();
                        let e_num2 = cx.entity().clone();
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("通用业务表单 · DatePicker / DateRangePicker / TimePicker / 可搜索 MultiSelect / 可键入 NumberField"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        DatePicker::new(
                                            "demo-date-picker",
                                            self.selected_date,
                                            chosen_height(25),
                                        )
                                        .today(CalendarDate::new(2026, 12, 30).expect("valid date"))
                                        .on_change(move |d, _, cx| {
                                            e_date.update(cx, |this, cx| {
                                                this.selected_date = d;
                                                this.last_action_log =
                                                    format!("DatePicker 选中: {}", d.format_iso())
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        DateRangePicker::new(
                                            "demo-date-range",
                                            self.selected_date_range,
                                            chosen_height(25),
                                        )
                                        .today(CalendarDate::new(2026, 12, 30).expect("valid date"))
                                        .on_change(move |r, _, cx| {
                                            e_rng.update(cx, |this, cx| {
                                                this.selected_date_range = r;
                                                this.last_action_log =
                                                    format!("DateRangePicker: {}", r.format_iso())
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        TimePicker::new(
                                            "demo-time-picker",
                                            self.selected_time,
                                            chosen_height(25),
                                        )
                                        .on_change(move |t, _, cx| {
                                            e_time.update(cx, |this, cx| {
                                                this.selected_time = t;
                                                this.last_action_log =
                                                    format!("TimePicker: {}", t.format(false))
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        MultiSelect::new(
                                            "demo-multi-select",
                                            [
                                                MultiSelectOption::new("rust", "Rust")
                                                    .group("核心技术栈"),
                                                MultiSelectOption::new("gpui", "GPUI 0.3")
                                                    .group("核心技术栈"),
                                                MultiSelectOption::new("g4", "Hardware G⁴")
                                                    .group("视觉规范"),
                                                MultiSelectOption::new("sf", "SF Symbols")
                                                    .group("视觉规范"),
                                            ],
                                            self.multi_selected.clone(),
                                            chosen_height(25),
                                        )
                                        .searchable(&self.multi_search_input)
                                        .on_change(move |set, _, cx| {
                                            e_ms.update(cx, |this, cx| {
                                                this.multi_selected = set;
                                                this.last_action_log = format!(
                                                    "MultiSelect 已选 {} 项",
                                                    this.multi_selected.len()
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        NumberField::new(
                                            "demo-num-budget",
                                            self.number_budget,
                                            chosen_height(25),
                                        )
                                        .range(0.0, 99999.0)
                                        .step(50.0)
                                        .prefix("$")
                                        .editable(&self.number_budget_input)
                                        .on_change(move |v, _, cx| {
                                            e_num1.update(cx, |this, cx| {
                                                this.number_budget = v;
                                                this.last_action_log =
                                                    format!("NumberField 预算: ${v:.0}").into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        NumberField::new(
                                            "demo-num-zoom",
                                            self.number_zoom,
                                            chosen_height(25),
                                        )
                                        .range(50.0, 300.0)
                                        .step(25.0)
                                        .suffix("%")
                                        .on_change(move |v, _, cx| {
                                            e_num2.update(cx, |this, cx| {
                                                this.number_zoom = v;
                                                this.last_action_log =
                                                    format!("NumberField 缩放: {v:.0}%").into();
                                                cx.notify();
                                            });
                                        }),
                                    ),
                            )
                    })
                    .child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!(
                                "当前值长度: {} chars · 字体栈: {} -> [{}]",
                                current_ime_text.chars().count(),
                                fonts.ui_sans,
                                fonts.ui_sans_fallbacks.join(", ")
                            )),
                    ),
            )
    }
}
