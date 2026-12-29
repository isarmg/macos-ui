//! Real diagnostics for arbitrary caller-provided control heights.
use gpui::{BorrowAppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use ui_kit::{Badge, Button, PopUpButton, PopUpOption, SegmentItem, SegmentedControl, TokenField};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, AppearanceMode, ControlHeight, TextScale, ThemeState};

pub struct CapsuleAudit { heights: [ControlHeight;2], text_scale: TextScale, short_labels: bool }
impl CapsuleAudit {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mode = AppearanceMode::from_launch_args(std::env::args())
            .unwrap_or_else(|| AppearanceMode::from_gpui(window.appearance()));
        let args: Vec<String> = std::env::args().collect();
        let short_labels = args.iter().any(|a| a=="--audit-short");
        let requested = args.iter().find_map(|a| a.strip_prefix("--audit-heights="));
        // These are developer choices for this diagnostic window, not
        // library presets. Any valid pair can be supplied at launch.
        let values: Vec<u32> = if let Some(value)=requested {
            value.split(',').map(|s| s.parse::<u32>().expect("height must be an integer")).collect()
        } else if args.iter().any(|a| a=="--audit-large-sizes") { vec![45,50] }
        else { vec![15,40] };
        assert_eq!(values.len(),2,"provide exactly two explicit audit heights");
        let heights=[ControlHeight::new(values[0]).expect("invalid first audit height"),
            ControlHeight::new(values[1]).expect("invalid second audit height")];
        let text_scale=if args.iter().any(|a| a=="--audit-text=large") {TextScale::Large}
            else if args.iter().any(|a| a=="--audit-text=compact") {TextScale::Compact}
            else if args.iter().any(|a| a=="--audit-text=comfortable") {TextScale::Comfortable}
            else {TextScale::Standard};
        cx.update_global::<ThemeState,_>(|theme,cx| {
            theme.set_appearance(mode,false,cx); theme.set_text_scale(text_scale,cx);
        });
        Self{heights,text_scale,short_labels}
    }
}
fn cell(child:impl IntoElement,row_h:f32)->gpui::Div {
    div().w(px(100.0)).h(px(row_h)).flex_shrink_0().flex()
        .items_center().justify_center().child(child)
}
impl Render for CapsuleAudit {
    fn render(&mut self,_window:&mut Window,cx:&mut Context<Self>)->impl IntoElement {
        let tokens=cx.theme_tokens().clone();
        let font=PlatformContext::global(cx).font_stack().ui_font();
        let sizes=self.heights;
        let state_size=sizes[1];
        let mut root=div().size_full().p(px(18.0)).flex().flex_col()
            .bg(tokens.surface.l1_card).font(font).text_color(tokens.text.primary).gap(px(4.0))
            .child(div().text_size(px(21.0)).font_weight(gpui::FontWeight::BOLD).child("Caller-owned capsule height / 自定义高度"))
            .child(div().text_size(px(12.0)).child(format!("Explicit H/font: {}/{:.1} px, {}/{:.1} px • body density {}",sizes[0].get(),f32::from(sizes[0].font_size()),sizes[1].get(),f32::from(sizes[1].font_size()),self.text_scale.label())));
        let mut heading=div().flex().flex_row().items_center()
            .child(cell(div().text_size(px(11.0)).child("高度 / 文本"),28.0));
        for label in ["Primary","Secondary","Tinted","Ghost","Danger","Segment","Badge","Chip"] {
            heading=heading.child(cell(div().text_size(px(11.0)).child(label),28.0));
        }
        root=root.child(heading);
        let labels=if self.short_labels {["A","中","Ág"]}else{["Ag9","中文","123"]};
        for size in sizes {
            let row_h=(size.get() as f32+9.0).max(40.0);
            for (idx,label) in labels.into_iter().enumerate() {
                let prefix=format!("H{}-{idx}",size.get());
                let mk=|variant|format!("audit-{prefix}-{variant}");
                let row=div().flex().flex_row().items_center()
                    .child(cell(div().text_size(px(11.0)).child(format!("H{} · {label}",size.get())),row_h))
                    .child(cell(Button::new(mk("primary"),label,size).primary(),row_h))
                    .child(cell(Button::new(mk("secondary"),label,size).secondary(),row_h))
                    .child(cell(Button::new(mk("tinted"),label,size).tinted(),row_h))
                    .child(cell(Button::new(mk("ghost"),label,size).ghost(),row_h))
                    .child(cell(Button::new(mk("danger"),label,size).destructive(),row_h))
                    .child(cell(SegmentedControl::new(mk("segment"),[SegmentItem::new("selected",label)],"selected",size),row_h))
                    .child(cell(Badge::new(label,size).accent(),row_h))
                    .child(cell(div().w(px(96.0)).child(TokenField::new(mk("chip"),[label],size)),row_h));
                root=root.child(row);
            }
        }
        root.child(div().flex().flex_row().items_center().gap(px(14.0))
            .child(Button::new("audit-icon","Ag9",state_size).secondary()
                .leading_icon(div().w(px(10.0)).h(px(10.0)).rounded(px(2.0)).bg(tokens.text.primary)))
            .child(PopUpButton::new("audit-popup",[PopUpOption::new("a","Ag9")],"a",state_size))
            .child(Button::new("audit-normal","Ag9",state_size))
            .child(Button::new("audit-disabled","Ag9",state_size).disabled(true))
            .child(SegmentedControl::new("audit-paired",[SegmentItem::new("a","Ag9"),SegmentItem::new("b","Ag9"),SegmentItem::new("c","Ag9").disabled(true)],"a",state_size))
            .child(Badge::new("Ag9",state_size).capsule(false)))
            .child(div().flex().flex_row().items_center().gap(px(18.0))
                .child(div().w(px(130.0)).flex().child(Button::new("audit-clamped","非常长的文本 Long label",state_size).secondary().full_width(true)))
                .child(Button::new("audit-icon-only","",state_size).secondary().leading_icon(div().w(px(10.0)).h(px(10.0)).rounded(px(2.0)).bg(tokens.text.primary))))
    }
}
