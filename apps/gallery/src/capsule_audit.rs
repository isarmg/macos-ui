//! Diagnostic matrix of the actual shared controls, not substitute drawing.
use gpui::{BorrowAppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use ui_kit::{Badge, Button, PopUpButton, PopUpOption, SegmentItem, SegmentedControl, TokenField};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, AppearanceMode, ControlSize, ThemeState};

pub struct CapsuleAudit;
impl CapsuleAudit {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mode = AppearanceMode::from_launch_args(std::env::args())
            .unwrap_or_else(|| AppearanceMode::from_gpui(window.appearance()));
        cx.update_global::<ThemeState, _>(|theme, cx| theme.set_appearance(mode, false, cx));
        Self
    }
}

fn cell(child: impl IntoElement) -> gpui::Div {
    div().w(px(100.0)).h(px(49.0)).flex_shrink_0().flex()
        .items_center().justify_center().child(child)
}

impl Render for CapsuleAudit {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let font = PlatformContext::global(cx).font_stack().ui_font();
        let mut root = div().size_full().p(px(18.0)).flex().flex_col()
            .bg(tokens.surface.l1_card).font(font).text_color(tokens.text.primary)
            .gap(px(5.0))
            .child(div().text_size(px(21.0)).font_weight(gpui::FontWeight::BOLD).child("Capsule alignment / 胶囊尺寸与文字居中"))
            .child(div().text_size(px(12.0)).child("Actual GPUI controls • identical labels • Xs 20 / Sm 24 logical px"));
        let mut heading = div().flex().flex_row().items_center()
            .child(cell(div().text_size(px(11.0)).child("规格 / 文本")));
        for label in ["Primary","Secondary","Tinted","Ghost","Danger","Segment","Badge","Chip"] {
            heading = heading.child(cell(div().text_size(px(11.0)).child(label)));
        }
        root = root.child(heading);
        for (size_label, size) in [("Xs",ControlSize::Xs),("Sm",ControlSize::Sm)] {
            for (idx,label) in ["Ag9","中文","123"].into_iter().enumerate() {
                let prefix = format!("{size_label}-{idx}");
                let mk = |variant| format!("audit-{prefix}-{variant}");
                let mut row = div().flex().flex_row().items_center()
                    .child(cell(div().text_size(px(11.0)).child(format!("{size_label} · {label}"))))
                    .child(cell(Button::new(mk("primary"),label).primary().size(size)))
                    .child(cell(Button::new(mk("secondary"),label).secondary().size(size)))
                    .child(cell(Button::new(mk("tinted"),label).tinted().size(size)))
                    .child(cell(Button::new(mk("ghost"),label).ghost().size(size)))
                    .child(cell(Button::new(mk("danger"),label).destructive().size(size)))
                    .child(cell(SegmentedControl::new(mk("segment"),[SegmentItem::new("selected",label)],"selected").size(size)));
                row = row.child(cell(Badge::new(label).accent().size(size)))
                    .child(cell(div().w(px(84.0)).child(TokenField::new(mk("chip"),[label]).chip_size(size))));
                root = root.child(row);
            }
        }
        root.child(div().flex().flex_row().items_center().gap(px(18.0))
            .child(Button::new("audit-icon","Ag9").secondary().size(ControlSize::Sm)
                .leading_icon(div().w(px(10.0)).h(px(10.0)).rounded(px(2.0)).bg(tokens.text.primary)))
            .child(PopUpButton::new("audit-popup",[PopUpOption::new("a","Ag9")],"a"))
            .child(Button::new("audit-disabled","Ag9").disabled(true).size(ControlSize::Sm))
            .child(SegmentedControl::new("audit-paired",[SegmentItem::new("a","Ag9"), SegmentItem::new("b","Ag9")],"a").size(ControlSize::Sm))
            .child(Badge::new("Ag9").size(ControlSize::Sm))
            .child(div().w(px(130.0)).flex().child(Button::new("audit-clamped","非常长的文本 Long label").secondary().size(ControlSize::Sm).full_width(true))))
    }
}
