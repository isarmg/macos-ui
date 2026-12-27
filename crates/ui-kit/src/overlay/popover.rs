//! L2 elevated `Popover` backed by `gpui_base::Popover`.
//!
//! Reuses `gpui-base` anchored positioning, viewport collision flipping, outside-click
//! dismissal, Escape key handling, and focus capture/restoration, presented with
//! `surface::l2_elevated_panel` (dual shadow + 1px inner micro-highlight + concentric radius)
//! and 150ms restrained entrance motion.

use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, Context, ElementId, FocusHandle, IntoElement,
    ParentElement, Pixels, RenderOnce, Styled, Window, div, px,
};
use gpui_base::{PopoverState, Selectable};
use ui_theme::{ActiveThemeExt, MotionCurve, PhysicalPixelGrid};

use crate::surface::l2_elevated_panel;

pub use gpui::Anchor as PopoverAnchor;

type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type ContentBuilder = Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverSurfaceStyle {
    /// Anchored Popover (`10px` outer radius; pair with `6px` padding → `4px` inner highlights).
    #[default]
    Popover,
    /// Context / Dropdown Menu (`8px` outer radius; pair with `4px` padding → `4px` menu rows).
    Menu,
}

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    anchor: Anchor,
    offset: Pixels,
    surface_style: PopoverSurfaceStyle,
    tracked_focus: Option<FocusHandle>,
    trigger: Option<TriggerBuilder>,
    content: Option<ContentBuilder>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::BottomLeft,
            offset: px(6.0),
            surface_style: PopoverSurfaceStyle::Popover,
            tracked_focus: None,
            trigger: None,
            content: None,
        }
    }

    /// Uses Apple HIG `Menu` corner metrics (`8px` outer radius for compact dropdown/context menus).
    pub fn menu_style(mut self) -> Self {
        self.surface_style = PopoverSurfaceStyle::Menu;
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// Move focus to a caller-owned content control on opening; restore the
    /// previous focus on dismissal through the platform interaction base.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.tracked_focus = Some(focus.clone());
        self
    }

    pub fn trigger<T: Selectable + IntoElement + 'static>(mut self, trigger: T) -> Self {
        self.trigger = Some(Box::new(move |is_open, _, _| {
            let open = trigger.is_open();
            trigger.open(open || is_open).into_any_element()
        }));
        self
    }

    pub fn content<F, E>(mut self, build: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            build(state, window, cx).into_any_element()
        }));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id_for_anim = self.id.clone();
        let mut pop = gpui_base::Popover::new(self.id)
            .anchor(self.anchor)
            .offset(self.offset);

        if let Some(focus) = self.tracked_focus {
            pop = pop.track_focus(&focus);
        }

        if let Some(trigger) = self.trigger {
            pop = pop.trigger_with(trigger);
        }

        let surface_style = self.surface_style;
        if let Some(build_content) = self.content {
            pop = pop.content(move |state, window, cx| {
                let mut tokens = cx.theme_tokens().clone();
                // Menus contain dense, actionable text. Keep their surface
                // opaque so the underlying titlebar/search text never shows
                // through an unselected item. Normal Popovers stay translucent.
                if surface_style == PopoverSurfaceStyle::Menu {
                    tokens.surface.l2_elevated.a = 1.0;
                }
                let grid = PhysicalPixelGrid::from_window(window);
                let body = build_content(state, window, cx);
                let outer_radius = match surface_style {
                    PopoverSurfaceStyle::Popover => tokens.radius.popover,
                    PopoverSurfaceStyle::Menu => tokens.radius.menu,
                };
                let panel = l2_elevated_panel(&tokens, grid, outer_radius, body);

                if tokens.motion.reduced {
                    panel.into_any_element()
                } else {
                    let anim_id = ElementId::Name(format!("{}-pop-reveal", id_for_anim).into());
                    div()
                        .child(panel)
                        .with_animation(
                            anim_id,
                            Animation::new(tokens.motion.standard)
                                .with_easing(MotionCurve::eval_ease_out),
                            |el, delta| el.opacity(delta),
                        )
                        .into_any_element()
                }
            });
        }

        pop
    }
}
