//! Right-click `ContextMenu` trigger container presenting an L2 Hardware G⁴ [`MenuList`]
//! wrapped in [`crate::surface::l2_elevated_panel`] anchored at the exact pointer coordinates,
//! with viewport clamping, keyboard navigation, `OverlayStack` Escape coordination,
//! occluding backdrop, and leaf-only dismissal.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, RenderOnce, SharedString, Styled,
    Window, anchored, deferred, div, point, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use super::layer_stack::{OverlayGuard, OverlayStack};
use super::menu::{MenuEntry, MenuList};
use crate::surface::l2_elevated_panel;

type MenuBuilder = Rc<dyn Fn(&mut Window, &mut App) -> Vec<MenuEntry>>;
type CloseCallback = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Default)]
struct ContextMenuState {
    position: Option<Point<Pixels>>,
    previous_focus: Option<FocusHandle>,
    overlay_guard: Option<OverlayGuard>,
}

/// Wraps every actionable leaf [`MenuEntry::Item`] so activating it also invokes `on_close`,
/// without closing on disabled items, headers, separators, submenus, or scrollbar drags.
fn attach_leaf_close(entries: Vec<MenuEntry>, on_close: CloseCallback) -> Vec<MenuEntry> {
    entries
        .into_iter()
        .map(|entry| match entry {
            MenuEntry::Item(mut item) => {
                if let Some(sub) = item.submenu.take() {
                    item.submenu = Some(attach_leaf_close(sub, on_close.clone()));
                } else if !item.disabled {
                    let prev = item.on_select.take();
                    let close = on_close.clone();
                    item.on_select = Some(Rc::new(move |window, cx| {
                        if let Some(ref handler) = prev {
                            handler(window, cx);
                        }
                        close(window, cx);
                    }));
                }
                MenuEntry::Item(item)
            }
            other => other,
        })
        .collect()
}

/// Wraps any element so right-clicking (`MouseButton::Right`) opens an L2 macOS 27 [`MenuList`]
/// at the cursor location.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    trigger: AnyElement,
    menu_builder: Option<MenuBuilder>,
    min_width: Pixels,
    max_height: Option<Pixels>,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            menu_builder: None,
            min_width: px(196.0),
            max_height: None,
        }
    }

    /// Sets menu entries built lazily when the context menu opens.
    pub fn menu(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> Vec<MenuEntry> + 'static,
    ) -> Self {
        self.menu_builder = Some(Rc::new(builder));
        self
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let layer_id: SharedString = format!("ctx-menu-{}", self.id).into();

        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-ctx-state", self.id).into()),
            cx,
            |_, _| ContextMenuState::default(),
        );
        let open_pos = state.read(cx).position;

        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-ctx-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        let close_fn: CloseCallback = {
            let st = state.clone();
            Rc::new(move |window, cx| {
                let prev_focus = st.update(cx, |s, cx| {
                    s.position = None;
                    s.overlay_guard = None;
                    cx.notify();
                    s.previous_focus.take()
                });
                if let Some(pf) = prev_focus {
                    window.focus(&pf, cx);
                }
            })
        };

        let open_state = state.clone();
        let open_focus = focus_handle.clone();
        let open_layer_id = layer_id.clone();

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .on_mouse_down(MouseButton::Right, move |ev: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let pos = ev.position;
                let prev_focus = window.focused(cx);
                let guard = cx
                    .try_global::<OverlayStack>()
                    .map(|stack| stack.acquire(open_layer_id.clone()));
                open_state.update(cx, |s, cx| {
                    s.position = Some(pos);
                    s.overlay_guard = guard;
                    if s.previous_focus.is_none() {
                        s.previous_focus = prev_focus;
                    }
                    cx.notify();
                });
                window.focus(&open_focus, cx);
            })
            .child(self.trigger);

        if let (Some(pos), Some(builder)) = (open_pos, self.menu_builder) {
            let raw_entries = builder(window, cx);
            let entries = attach_leaf_close(raw_entries, close_fn.clone());
            let nav_id = ElementId::Name(format!("{}-ctx-nav", self.id).into());
            let mut menu = MenuList::new()
                .entries(entries)
                .min_width(self.min_width)
                .keyboard_navigation(nav_id, &focus_handle);
            if let Some(mh) = self.max_height {
                menu = menu.max_height(mh);
            }

            let mut menu_tokens = tokens.clone();
            menu_tokens.surface.l2_elevated.a = 1.0;
            let surface_panel = l2_elevated_panel(&menu_tokens, grid, tokens.radius.menu, menu);

            let close_esc = close_fn.clone();
            let close_cancel = close_fn.clone();
            let esc_layer_id = layer_id.clone();
            let cancel_layer_id = layer_id;
            let menu_el = div()
                .id(ElementId::Name(format!("{}-ctx-wrap", self.id).into()))
                .key_context("PopoverContent")
                .track_focus(&focus_handle)
                .on_action(move |_: &gpui_base::actions::Cancel, window, cx| {
                    let topmost = cx
                        .try_global::<OverlayStack>()
                        .is_none_or(|s| s.is_topmost(&cancel_layer_id));
                    if topmost {
                        cx.stop_propagation();
                        close_cancel(window, cx);
                    }
                })
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key.as_str() == "escape" {
                        let topmost = cx
                            .try_global::<OverlayStack>()
                            .is_none_or(|s| s.is_topmost(&esc_layer_id));
                        if topmost {
                            cx.stop_propagation();
                            close_esc(window, cx);
                        }
                    }
                })
                .on_any_mouse_down(|_, _, cx| {
                    cx.stop_propagation();
                })
                .child(surface_panel);

            let close_outside = close_fn;
            let viewport = window.viewport_size();
            // Place backdrop strictly below `gpui_base::popup::POPUP_PRIORITY` (100) within
            // the active dialog/root layer so nested submenus (`layer_priority(100)`) paint above it.
            let overlay_priority = gpui_base::layer_priority(90);
            let overlay = deferred(
                anchored()
                    .position(point(px(0.0), px(0.0)))
                    .child(
                        div()
                            .id(ElementId::Name(format!("{}-ctx-layer", self.id).into()))
                            .w(viewport.width)
                            .h(viewport.height)
                            .occlude()
                            .on_any_mouse_down(move |_, window, cx| {
                                cx.stop_propagation();
                                close_outside(window, cx);
                            })
                            .child(
                                anchored()
                                    .position(pos)
                                    .snap_to_window_with_margin(px(8.0))
                                    .child(menu_el),
                            ),
                    ),
            )
            .with_priority(overlay_priority);

            root = root.child(overlay);
        }

        root
    }
}
