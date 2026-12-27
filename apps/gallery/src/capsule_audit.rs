//! Diagnostic matrix of the actual shared controls, not substitute drawing.
use gpui::{BorrowAppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use ui_kit::{Badge, Button, PopUpButton, PopUpOption, SegmentItem, SegmentedControl, TokenField};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, AppearanceMode, ControlSize, TextScale, ThemeState};

pub struct CapsuleAudit { large_sizes: bool, text_scale: TextScale, short_labels: bool }
impl CapsuleAudit {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mode = AppearanceMode::from_launch_args(std::env::args())
            .unwrap_or_else(|| AppearanceMode::from_gpui(window.appearance()));
        let args: Vec<String> = std::env::args().collect();
        let short_labels = args.iter().any(|a| a == "--audit-short");
        let large_sizes = args.iter().any(|a| a == "--audit-large-sizes");
        let text_scale = if args.iter().any(|a| a == "--audit-text=large") { TextScale::Large }
            else if args.iter().any(|a| a == "--audit-text=compact") { TextScale::Compact }
            else if args.iter().any(|a| a == "--audit-text=comfortable") { TextScale::Comfortable }
            else { TextScale::Standard };
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_appearance(mode, false, cx);
            theme.set_text_scale(text_scale, cx);
        });
        Self { large_sizes, text_scale, short_labels }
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
        let sizes = if self.large_sizes { [("Md",ControlSize::Md),("Xl",ControlSize::Xl)] }
            else { [("Xs",ControlSize::Xs),("Sm",ControlSize::Sm)] };
        let state_size = sizes[1].1;
        let mut root = div().size_full().p(px(18.0)).flex().flex_col()
            .bg(tokens.surface.l1_card).font(font).text_color(tokens.text.primary)
            .gap(px(5.0))
            .child(div().text_size(px(21.0)).font_weight(gpui::FontWeight::BOLD).child("Capsule alignment / 胶囊尺寸与文字居中"))
            .child(div().text_size(px(12.0)).child(format!("Actual GPUI controls • {} {}/{} px / {} {}/{} px • {}", sizes[0].0, f32::from(sizes[0].1.scaled_height(self.text_scale)), f32::from(sizes[0].1.scaled_font_size(self.text_scale)), sizes[1].0, f32::from(sizes[1].1.scaled_height(self.text_scale)), f32::from(sizes[1].1.scaled_font_size(self.text_scale)), self.text_scale.label())));
        let mut heading = div().flex().flex_row().items_center()
            .child(cell(div().text_size(px(11.0)).child("规格 / 文本")));
        for label in ["Primary","Secondary","Tinted","Ghost","Danger","Segment","Badge","Chip"] {
            heading = heading.child(cell(div().text_size(px(11.0)).child(label)));
        }
        root = root.child(heading);
        let labels = if self.short_labels { ["A","中","Ág"] } else { ["Ag9","中文","123"] };
        for (size_label, size) in sizes {
            for (idx,label) in labels.into_iter().enumerate() {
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
                    .child(cell(div().w(px(96.0)).child(TokenField::new(mk("chip"),[label]).chip_size(size))));
                root = root.child(row);
            }
        }
        root.child(div().flex().flex_row().items_center().gap(px(18.0))
            .child(Button::new("audit-icon","Ag9").secondary().size(state_size)
                .leading_icon(div().w(px(10.0)).h(px(10.0)).rounded(px(2.0)).bg(tokens.text.primary)))
            .child(PopUpButton::new("audit-popup",[PopUpOption::new("a","Ag9")],"a").size(state_size))
            .child(Button::new("audit-normal","Ag9").size(state_size))
            .child(Button::new("audit-disabled","Ag9").disabled(true).size(state_size))
            .child(SegmentedControl::new("audit-paired",[SegmentItem::new("a","Ag9"), SegmentItem::new("b","Ag9"), SegmentItem::new("c","Ag9").disabled(true)],"a").size(state_size))
            .child(Badge::new("Ag9").capsule(false).size(state_size)))
            .child(div().flex().flex_row().items_center().gap(px(18.0))
            .child(div().w(px(130.0)).flex().child(Button::new("audit-clamped","非常长的文本 Long label").secondary().size(state_size).full_width(true))))
    }
}
