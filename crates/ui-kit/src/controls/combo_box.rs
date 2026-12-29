//! Apple macOS 27 `ComboBox` (`NSComboBox`) combining editable IME text input (`gpui_base::Input`)
//! with a trailing Liquid Glass dropdown trigger and anchored `MenuList` suggestions.

use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::FluentBuilder, px,
};
use gpui_base::{Input, InputBase, Selectable, input::InputState};
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ControlHeight, PhysicalPixelGrid};

use crate::overlay::{MenuItem, MenuList, Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_continuous_layer};

type SelectHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ComboBox {
    id: ElementId,
    state: Entity<InputState>,
    options: Vec<SharedString>,
    height: ControlHeight,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl ComboBox {
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<InputState>,
        options: impl IntoIterator<Item = SharedString>,
        height: ControlHeight,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            options: options.into_iter().collect(),
            height,
            disabled: false,
            on_select: None,
        }
    }

    pub fn height(mut self, height: ControlHeight) -> Self {
        self.height = height;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ComboBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let is_focused = super::sync_input_focus(&self.state, self.disabled, window, cx);
        let current_val: SharedString = self.state.read(cx).value().to_string().into();

        let border_color = if is_focused {
            tokens.control.input_border_focus
        } else {
            tokens.control.input_border
        };
        let fill_color = if self.disabled {
            tokens.control.input_bg_disabled
        } else if tokens.mode.is_dark() && is_focused {
            gpui::Hsla::from(gpui::rgba(0xFFFFFF18))
        } else {
            tokens.control.input_bg
        };

        let chevron_fg = if self.disabled {
            tokens.text.disabled
        } else {
            tokens.text.secondary
        };
        let chevron_bg = tokens.control.track_well;
        let chevron_hover = tokens.control.fill_ghost_active;
        let trigger_id = ElementId::Name(format!("{}-drop-trigger", self.id).into());
        let drop_inset = grid.snap(px((f32::from(height) * 0.14).clamp(2.0, 4.0)));
        let drop_size = px((f32::from(height) - 2.0 * f32::from(drop_inset)).max(8.0));
        let drop_r = px((f32::from(radius) - f32::from(drop_inset)).max(2.0));

        let drop_spec = tokens.corner(drop_r);
        let disabled = self.disabled;
        let chev_sz = grid.snap(metrics.icon_size * 0.65);
        let build_drop_trigger = move |is_open: bool| {
            gpui_base::Button::new(trigger_id)
                .focusable(false)
                .disabled(disabled)
                .open(is_open)
                .accessibility_label("Show suggestions")
                .relative()
                .w(drop_size)
                .h(drop_size)
                .rounded(drop_r)
                .flex()
                .items_center()
                .justify_center()
                .hover(|s| s)
                .child(interactive_continuous_layer(
                    drop_spec,
                    if is_open { chevron_hover } else { chevron_bg },
                    chevron_hover,
                    disabled,
                    None,
                    None,
                ))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let mut pb = PathBuilder::stroke(px(1.4));
                            pb.move_to(point(px(ox + w * 0.24), px(oy + h * 0.36)));
                            pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.66)));
                            pb.line_to(point(px(ox + w * 0.76), px(oy + h * 0.36)));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, chevron_fg);
                            }
                        },
                    )
                    .relative()
                    .w(chev_sz)
                    .h(chev_sz),
                )
        };

        let options = self.options;
        let input_for_menu = self.state.clone();
        let on_select = self.on_select;
        let menu_id = self.id.clone();

        let dropdown = if disabled {
            build_drop_trigger(false).into_any_element()
        } else {
            let menu_focus = window
                .use_keyed_state(
                    ElementId::Name(format!("{}-cb-menu-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            let menu_nav_focus = menu_focus.clone();
            Popover::new(ElementId::Name(format!("{}-pop", self.id).into()))
                .menu_style()
                .anchor(PopoverAnchor::BottomRight)
                .track_focus(&menu_focus)
                .trigger_with(move |is_open, _, _| build_drop_trigger(is_open))
                .content(move |_pop_state, _window, cx| {
                    let pop_entity = cx.entity().clone();
                    let nav_id = ElementId::Name(format!("{}-cb-nav", menu_id).into());
                    let mut list = MenuList::new()
                        .min_width(px(172.0))
                        .keyboard_navigation(nav_id, &menu_nav_focus);
                    for (idx, opt) in options.iter().enumerate() {
                        let is_sel = *opt == current_val;
                        let val = opt.clone();
                        let st = input_for_menu.clone();
                        let pop_close = pop_entity.clone();
                        let cb = on_select.clone();
                        let item_id = ElementId::Name(format!("{}-cb-opt-{}", menu_id, idx).into());
                        list = list.item(
                            MenuItem::new(item_id, opt.clone())
                                .checked(is_sel)
                                .on_select(move |window, cx| {
                                    st.update(cx, |s, cx| s.set_value(val.clone(), window, cx));
                                    pop_close.update(cx, |p, cx| p.dismiss(window, cx));
                                    if let Some(ref h) = cb {
                                        h(val.clone(), window, cx);
                                    }
                                }),
                        );
                    }
                    list
                })
                .into_any_element()
        };

        InputBase::new(self.id)
            .semantic_owner(self.state.entity_id())
            .focused(is_focused)
            .disabled(self.disabled)
            .relative()
            .w_full()
            .h(height)
            .pl(grid.snap(px(8.0)))
            .pr(drop_inset)
            .rounded(radius)
            .flex()
            .flex_row()
            .items_center()
            .gap(metrics.gap)
            .font(super::capsule_label::label_font(metrics, cx))
            .text_size(metrics.text_size)
            .line_height(metrics.line_height)
            .text_color(if self.disabled {
                tokens.text.disabled
            } else {
                tokens.text.primary
            })
            .child(continuous_layer(
                spec,
                Some(fill_color),
                Some((border_color, hairline)),
                None,
            ))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.state))
                    .when(self.disabled, |el| {
                        el.child(div().absolute().inset_0().occlude())
                    }),
            )
            .child(div().relative().flex_shrink_0().child(dropdown))
    }
}
