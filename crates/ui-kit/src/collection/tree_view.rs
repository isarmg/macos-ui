//! Standalone hierarchical `TreeView` independent of [`crate::chrome::Sidebar`].
//!
//! Supports arbitrary depth nesting, expand/collapse disclosure toggles, single & multi-select
//! (`Cmd/Ctrl+Click` toggle + `Shift+Click` range), keyboard `Up/Down/Left/Right` navigation,
//! leading vector icons, and optional trailing badges.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::{
    App, AppContext, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::collection::table::apply_multi_select;
use crate::controls::{DisclosureTriangle, Icon, IconName};
use crate::focus::apply_focus_ring;
use crate::surface::{continuous_layer, interactive_continuous_layer};

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub badge: Option<SharedString>,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn leaf(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            children: Vec::new(),
        }
    }

    pub fn branch(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = TreeNode>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            children: children.into_iter().collect(),
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct VisibleTreeRow {
    pub id: SharedString,
    pub label: SharedString,
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
    pub icon: Option<IconName>,
    pub badge: Option<SharedString>,
    pub parent_id: Option<SharedString>,
}

/// Flattens a hierarchical [`TreeNode`] forest into visible rows respecting `expanded_ids`.
pub fn flatten_visible_tree(
    nodes: &[TreeNode],
    expanded_ids: &BTreeSet<SharedString>,
) -> Vec<VisibleTreeRow> {
    fn walk(
        nodes: &[TreeNode],
        depth: usize,
        parent_id: Option<SharedString>,
        expanded_ids: &BTreeSet<SharedString>,
        out: &mut Vec<VisibleTreeRow>,
    ) {
        for n in nodes {
            let has_children = !n.children.is_empty();
            let expanded = has_children && expanded_ids.contains(&n.id);
            out.push(VisibleTreeRow {
                id: n.id.clone(),
                label: n.label.clone(),
                depth,
                has_children,
                expanded,
                icon: n.icon,
                badge: n.badge.clone(),
                parent_id: parent_id.clone(),
            });
            if expanded {
                walk(&n.children, depth + 1, Some(n.id.clone()), expanded_ids, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, 0, None, expanded_ids, &mut out);
    out
}

type SelectHandler = Rc<dyn Fn(BTreeSet<SharedString>, &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(SharedString, bool, &mut Window, &mut App)>;
type MoveHandler = Rc<dyn Fn(SharedString, SharedString, &mut Window, &mut App)>;

#[derive(Clone, Debug)]
struct TreeDragPayload {
    tree_id: SharedString,
    node_id: SharedString,
    label: SharedString,
}

struct TreeDragGhostView {
    label: SharedString,
}

impl gpui::Render for TreeDragGhostView {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens();
        div()
            .px(px(9.0))
            .py(px(3.5))
            .rounded(px(7.0))
            .bg(tokens.surface.l2_elevated)
            .border_1()
            .border_color(tokens.control.accent)
            .text_size(tokens.typography.caption)
            .text_color(tokens.text.primary)
            .child(self.label.clone())
    }
}

#[derive(IntoElement)]
pub struct TreeView {
    id: ElementId,
    nodes: Vec<TreeNode>,
    expanded_ids: BTreeSet<SharedString>,
    selected_ids: BTreeSet<SharedString>,
    indent_step: Pixels,
    framed: bool,
    on_select: Option<SelectHandler>,
    on_toggle: Option<ToggleHandler>,
    on_move: Option<MoveHandler>,
}

impl TreeView {
    pub fn new(id: impl Into<ElementId>, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        Self {
            id: id.into(),
            nodes: nodes.into_iter().collect(),
            expanded_ids: BTreeSet::new(),
            selected_ids: BTreeSet::new(),
            indent_step: px(16.0),
            framed: true,
            on_select: None,
            on_toggle: None,
            on_move: None,
        }
    }

    /// Enables drag-and-drop node reparenting/reordering (`(dragged_id, target_id)`).
    pub fn on_move(
        mut self,
        handler: impl Fn(SharedString, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(handler));
        self
    }

    pub fn expanded_ids(mut self, ids: BTreeSet<SharedString>) -> Self {
        self.expanded_ids = ids;
        self
    }

    pub fn selected_ids(mut self, ids: BTreeSet<SharedString>) -> Self {
        self.selected_ids = ids;
        self
    }

    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(BTreeSet<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TreeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();
        let radius = tokens.radius.card;
        let frame_spec = tokens.corner(radius);
        let row_spec = tokens.corner(tokens.radius.control);
        let row_h = grid.snap_even(px(26.0));

        let rows = flatten_visible_tree(&self.nodes, &self.expanded_ids);
        let row_count = rows.len();
        let row_ids: Vec<SharedString> = rows.iter().map(|r| r.id.clone()).collect();
        let parent_map: Rc<std::collections::HashMap<SharedString, Option<SharedString>>> = Rc::new(
            rows.iter()
                .map(|r| (r.id.clone(), r.parent_id.clone()))
                .collect(),
        );
        let is_ancestor = |candidate: &str,
                           target: &str,
                           parents: &std::collections::HashMap<SharedString, Option<SharedString>>|
         -> bool {
            let mut cur = target;
            for _ in 0..=parents.len() {
                let Some(Some(parent)) = parents.get(cur) else {
                    return false;
                };
                if parent.as_ref() == candidate {
                    return true;
                }
                cur = parent.as_ref();
            }
            false
        };
        let selected_indices: BTreeSet<usize> = rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| self.selected_ids.contains(&r.id).then_some(i))
            .collect();
        let first_sel_idx = selected_indices.iter().next().copied();

        let anchor_state = window.use_keyed_state(
            ElementId::Name(format!("{}-tree-anchor", self.id).into()),
            cx,
            |_, _| first_sel_idx,
        );
        if anchor_state.read(cx).is_some_and(|a| a >= row_count) {
            anchor_state.update(cx, |a, _| {
                *a = if row_count == 0 {
                    None
                } else {
                    first_sel_idx.or(Some(row_count - 1))
                };
            });
        }
        let active_idx = anchor_state
            .read(cx)
            .filter(|&a| a < row_count && selected_indices.contains(&a))
            .or(first_sel_idx);
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tree-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        let mut list_col = div()
            .relative()
            .w_full()
            .p(px(5.0))
            .flex()
            .flex_col()
            .gap(px(1.0));

        for (idx, row) in rows.iter().enumerate() {
            let is_sel = self.selected_ids.contains(&row.id);
            let bg = if is_sel {
                tokens.control.selection_bg
            } else {
                gpui::transparent_black()
            };
            let hover_bg = if is_sel {
                tokens.control.selection_bg
            } else {
                tokens.control.selection_hover_bg
            };
            let border = if is_sel && is_dark {
                Some((tokens.control.accent_tinted_rim, hairline))
            } else {
                None
            };
            let fg = if is_sel {
                tokens.control.selection_text
            } else {
                tokens.text.primary
            };
            let icon_col = if is_sel {
                tokens.control.selection_text
            } else {
                tokens.text.secondary
            };

            let indent = px(6.0 + (row.depth as f32) * f32::from(self.indent_step));
            let row_id_el = ElementId::Name(format!("{}-node-{}", self.id, row.id).into());
            let toggle_id = ElementId::Name(format!("{}-toggle-{}", self.id, row.id).into());
            let on_toggle = self.on_toggle.clone();
            let node_id_toggle = row.id.clone();

            let mut row_el = div()
                .id(row_id_el)
                .relative()
                .w_full()
                .h(row_h)
                .pl(indent)
                .pr(px(8.0))
                .rounded(tokens.radius.control)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .hover(|s| s)
                .child(interactive_continuous_layer(
                    row_spec, bg, hover_bg, false, border, None,
                ))
                .child(if row.has_children {
                    let expanded = row.expanded;
                    div()
                        .relative()
                        .flex_shrink_0()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .child(DisclosureTriangle::new(toggle_id, expanded).on_toggle(
                            move |next, _, w, cx| {
                                cx.stop_propagation();
                                if let Some(ref h) = on_toggle {
                                    h(node_id_toggle.clone(), next, w, cx);
                                }
                            },
                        ))
                } else {
                    div().w(px(16.0)).h(px(16.0)).flex_shrink_0()
                })
                .when_some(row.icon, |el, ic| {
                    el.child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .child(Icon::new(ic).size(px(14.0)).color(icon_col)),
                    )
                })
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(tokens.typography.body_sm)
                        .font_weight(if is_sel {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(fg)
                        .child(row.label.clone()),
                )
                .when_some(row.badge.clone(), |el, badge| {
                    el.child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .text_size(tokens.typography.caption1)
                            .text_color(if is_sel {
                                tokens.control.selection_text.opacity(0.85)
                            } else {
                                tokens.text.tertiary
                            })
                            .child(badge),
                    )
                });

            if let Some(ref on_sel) = self.on_select {
                let on_sel = on_sel.clone();
                let cur_indices = selected_indices.clone();
                let ids_cl = row_ids.clone();
                let anchor_cl = anchor_state.clone();
                row_el = row_el.on_click(move |ev: &ClickEvent, window, cx| {
                    let mods = ev.modifiers();
                    let anchor = *anchor_cl.read(cx);
                    let (next_idx_set, next_anchor) = apply_multi_select(
                        &cur_indices,
                        anchor,
                        idx,
                        mods.shift,
                        mods.control || mods.platform,
                    );
                    anchor_cl.update(cx, |a, _| *a = Some(next_anchor));
                    let next_ids: BTreeSet<SharedString> = next_idx_set
                        .into_iter()
                        .filter_map(|i| ids_cl.get(i).cloned())
                        .collect();
                    on_sel(next_ids, window, cx);
                });
            }

            if let Some(ref on_mv) = self.on_move {
                let tree_key: SharedString = format!("{}", self.id).into();
                let target_id = row.id.clone();
                let drag_id = row.id.clone();
                let drag_label = row.label.clone();
                let payload = TreeDragPayload {
                    tree_id: tree_key.clone(),
                    node_id: drag_id,
                    label: drag_label,
                };
                let tree_over = tree_key.clone();
                let target_over = target_id.clone();
                let parents_over = parent_map.clone();
                let parents_drop = parent_map.clone();
                let drop_accent = tokens.control.accent;
                let cb_mv = on_mv.clone();
                row_el = row_el
                    .on_drag(payload, |p, _, _, cx| {
                        let lbl = p.label.clone();
                        cx.new(move |_| TreeDragGhostView { label: lbl })
                    })
                    .drag_over::<TreeDragPayload>(move |style, p, _, _| {
                        if p.tree_id == tree_over
                            && p.node_id != target_over
                            && !is_ancestor(p.node_id.as_ref(), target_over.as_ref(), &parents_over)
                        {
                            style.border_b_2().border_color(drop_accent)
                        } else {
                            style
                        }
                    })
                    .on_drop::<TreeDragPayload>(move |p, window, cx| {
                        if p.tree_id == tree_key
                            && p.node_id != target_id
                            && !is_ancestor(p.node_id.as_ref(), target_id.as_ref(), &parents_drop)
                        {
                            cb_mv(p.node_id.clone(), target_id.clone(), window, cx);
                        }
                    });
            }

            list_col = list_col.child(row_el);
        }

        let key_rows = rows;
        let key_select = self.on_select;
        let key_toggle = self.on_toggle;
        let key_anchor = anchor_state;
        let focus_click = focus_handle.clone();
        let focus_tokens = tokens.clone();

        let mut container = div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .relative()
            .w_full()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_click, cx);
            })
            .when(self.framed, |el| {
                el.rounded(radius).child(continuous_layer(
                    frame_spec,
                    Some(tokens.surface.l1_content),
                    None,
                    None,
                ))
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.as_str();
                if key_rows.is_empty() {
                    return;
                }
                match key {
                    "down" | "up" | "home" | "end" => {
                        if let Some(ref on_sel) = key_select
                            && let Some(next) = crate::collection::virtual_list::next_nav_index(
                                active_idx,
                                key_rows.len(),
                                key,
                            )
                        {
                            cx.stop_propagation();
                            key_anchor.update(cx, |a, _| *a = Some(next));
                            let mut set = BTreeSet::new();
                            set.insert(key_rows[next].id.clone());
                            on_sel(set, window, cx);
                        }
                    }
                    "right" => {
                        if let Some(cur) = active_idx
                            && let Some(row) = key_rows.get(cur)
                        {
                            cx.stop_propagation();
                            if row.has_children && !row.expanded {
                                if let Some(ref on_tog) = key_toggle {
                                    on_tog(row.id.clone(), true, window, cx);
                                }
                            } else if row.expanded
                                && cur + 1 < key_rows.len()
                                && let Some(ref on_sel) = key_select
                            {
                                key_anchor.update(cx, |a, _| *a = Some(cur + 1));
                                let mut set = BTreeSet::new();
                                set.insert(key_rows[cur + 1].id.clone());
                                on_sel(set, window, cx);
                            }
                        }
                    }
                    "left" => {
                        if let Some(cur) = active_idx
                            && let Some(row) = key_rows.get(cur)
                        {
                            cx.stop_propagation();
                            if row.has_children && row.expanded {
                                if let Some(ref on_tog) = key_toggle {
                                    on_tog(row.id.clone(), false, window, cx);
                                }
                            } else if let Some(ref pid) = row.parent_id
                                && let Some(ref on_sel) = key_select
                            {
                                if let Some(p_idx) = key_rows.iter().position(|r| &r.id == pid) {
                                    key_anchor.update(cx, |a, _| *a = Some(p_idx));
                                }
                                let mut set = BTreeSet::new();
                                set.insert(pid.clone());
                                on_sel(set, window, cx);
                            }
                        }
                    }
                    _ => {}
                }
            })
            .child(list_col);

        if self.framed {
            container = container.child(continuous_layer(
                frame_spec,
                None,
                Some((tokens.border.hairline, hairline)),
                None,
            ));
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_tree_respects_expanded_state_and_tracks_parents() {
        let tree = vec![TreeNode::branch(
            "root",
            "Root",
            [
                TreeNode::branch("src", "src", [TreeNode::leaf("lib", "lib.rs")]),
                TreeNode::leaf("cargo", "Cargo.toml"),
            ],
        )];

        let empty = BTreeSet::new();
        assert_eq!(flatten_visible_tree(&tree, &empty).len(), 1);

        let exp1 = BTreeSet::from([SharedString::from("root")]);
        let r1 = flatten_visible_tree(&tree, &exp1);
        assert_eq!(r1.len(), 3);
        assert_eq!(r1[1].parent_id.as_deref(), Some("root"));

        let exp2 = BTreeSet::from([SharedString::from("root"), SharedString::from("src")]);
        let r2 = flatten_visible_tree(&tree, &exp2);
        assert_eq!(r2.len(), 4);
        assert_eq!(r2[2].depth, 2);
        assert_eq!(r2[2].parent_id.as_deref(), Some("src"));
    }
}
