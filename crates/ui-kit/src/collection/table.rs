//! Apple macOS 27 alternating zebra-striped `TableView` (`NSTableView`).
//!
//! Features:
//! - `26px` relaxed row height & physical-pixel hairline column dividers
//! - Optional **virtualized scrolling** via `gpui::uniform_list` + [`OverlayScrollbar`] when `.max_height(...)` is set
//! - **Custom cell renderers** (`TableRow::cell_widget`) alongside lightweight string cells
//! - **Single & Multi-Select** (`Cmd/Ctrl+Click` toggle + `Shift+Click` range selection)
//! - **Interactive column resizing** (`.resizable(true)` + `.on_column_resize(...)`)
//! - **Keyboard Up/Down/Home/End navigation** and GPU vector sort chevrons.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, DispatchPhase, ElementId, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, PathBuilder, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, UniformListScrollHandle, Window, canvas, div, point, prelude::FluentBuilder, px,
    uniform_list,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::chrome::OverlayScrollbar;
use crate::collection::virtual_list::next_nav_index;
use crate::controls::{FinderTagColor, TagDot};
use crate::focus::apply_focus_ring;
use crate::surface::continuous_layer;

pub type TableCellRenderer = Rc<dyn Fn(bool, &mut Window, &mut App) -> AnyElement>;

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub title: SharedString,
    pub width: Option<Pixels>,
    pub min_width: Pixels,
    pub align_right: bool,
}

impl TableColumn {
    pub fn flex(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: None,
            min_width: px(64.0),
            align_right: false,
        }
    }

    pub fn fixed(title: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            title: title.into(),
            width: Some(width),
            min_width: px(48.0),
            align_right: false,
        }
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn align_right(mut self) -> Self {
        self.align_right = true;
        self
    }
}

#[derive(Clone)]
pub struct TableRow {
    pub id: SharedString,
    pub cells: Vec<SharedString>,
    pub custom_cells: BTreeMap<usize, TableCellRenderer>,
    pub tag: Option<FinderTagColor>,
}

impl std::fmt::Debug for TableRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TableRow")
            .field("id", &self.id)
            .field("cells", &self.cells)
            .field("custom_cell_count", &self.custom_cells.len())
            .field("tag", &self.tag)
            .finish()
    }
}

impl TableRow {
    pub fn new(
        id: impl Into<SharedString>,
        cells: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            custom_cells: BTreeMap::new(),
            tag: None,
        }
    }

    /// Attaches a custom element renderer to column `col_idx` (e.g. a `Badge`, `ProgressBar`,
    /// or inline action button). Receives `is_selected: bool`.
    pub fn cell_widget(
        mut self,
        col_idx: usize,
        renderer: impl Fn(bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.custom_cells.insert(col_idx, Rc::new(renderer));
        self
    }

    /// Attaches an optional macOS Finder Tag colored dot to the leading column of this row.
    pub fn tag(mut self, tag: FinderTagColor) -> Self {
        self.tag = Some(tag);
        self
    }
}

/// Applies desktop multi-selection semantics (`Shift+Click` range, `Cmd/Ctrl+Click` toggle,
/// or plain single-row click).
pub fn apply_multi_select(
    current: &BTreeSet<usize>,
    anchor: Option<usize>,
    clicked: usize,
    shift: bool,
    toggle_mod: bool,
) -> (BTreeSet<usize>, usize) {
    let mut next = current.clone();
    if shift {
        let start = anchor.unwrap_or(clicked);
        let (lo, hi) = if start <= clicked {
            (start, clicked)
        } else {
            (clicked, start)
        };
        if !toggle_mod {
            next.clear();
        }
        for i in lo..=hi {
            next.insert(i);
        }
        (next, start)
    } else if toggle_mod {
        if !next.remove(&clicked) {
            next.insert(clicked);
        }
        (next, clicked)
    } else {
        next.clear();
        next.insert(clicked);
        (next, clicked)
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type MultiSelectHandler = Rc<dyn Fn(BTreeSet<usize>, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ResizeHandler = Rc<dyn Fn(usize, Pixels, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default)]
struct ColumnDragState {
    dragging: Option<(usize, f32, f32)>, // (col_idx, start_x, start_width)
}

#[derive(IntoElement)]
pub struct TableView {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    selected_index: Option<usize>,
    selected_indices: BTreeSet<usize>,
    sort_column: Option<(usize, bool)>,
    max_height: Option<Pixels>,
    resizable: bool,
    scroll_handle: Option<UniformListScrollHandle>,
    on_select: Option<SelectHandler>,
    on_multi_select: Option<MultiSelectHandler>,
    on_sort: Option<SortHandler>,
    on_column_resize: Option<ResizeHandler>,
}

impl TableView {
    pub fn new(
        id: impl Into<ElementId>,
        columns: impl IntoIterator<Item = TableColumn>,
        rows: impl IntoIterator<Item = TableRow>,
    ) -> Self {
        Self {
            id: id.into(),
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            selected_index: None,
            selected_indices: BTreeSet::new(),
            sort_column: None,
            max_height: None,
            resizable: false,
            scroll_handle: None,
            on_select: None,
            on_multi_select: None,
            on_sort: None,
            on_column_resize: None,
        }
    }

    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Enables multi-row selection highlighting alongside optional [`Self::on_multi_select`].
    pub fn selected_indices(mut self, indices: BTreeSet<usize>) -> Self {
        self.selected_indices = indices;
        self
    }

    pub fn sort_column(mut self, col_idx: usize, ascending: bool) -> Self {
        self.sort_column = Some((col_idx, ascending));
        self
    }

    /// Caps the table body height and activates O(visible_rows) `uniform_list` virtualization
    /// with a macOS 27 [`OverlayScrollbar`].
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Enables dragging column header borders to resize fixed-width columns.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_multi_select(
        mut self,
        handler: impl Fn(BTreeSet<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_multi_select = Some(Rc::new(handler));
        self
    }

    pub fn on_sort(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    pub fn on_column_resize(
        mut self,
        handler: impl Fn(usize, Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_resize = Some(Rc::new(handler));
        self
    }
}

#[allow(clippy::too_many_arguments)]
fn build_table_row(
    table_id: &ElementId,
    row_idx: usize,
    row: &TableRow,
    columns: &[TableColumn],
    is_sel: bool,
    row_h: Pixels,
    zebra_bg: gpui::Hsla,
    tokens: &ui_theme::ThemeTokens,
    selected_indices: &BTreeSet<usize>,
    anchor_state: &gpui::Entity<Option<usize>>,
    on_select: &Option<SelectHandler>,
    on_multi_select: &Option<MultiSelectHandler>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let row_id = ElementId::Name(format!("{}-row-{}", table_id, row.id).into());
    let hover_bg = tokens.control.selection_hover_bg;
    let clickable = on_select.is_some() || on_multi_select.is_some();

    let hairline = PhysicalPixelGrid::from_window(window).hairline();
    let mut row_el = div()
        .id(row_id)
        .h(row_h)
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .when(clickable, |r| r.cursor_pointer())
        .when(is_sel, |r| {
            r.bg(tokens.control.selection_bg)
                .text_color(tokens.control.selection_text)
                .when(tokens.mode.is_dark(), |dr| {
                    dr.border_t(hairline)
                        .border_b(hairline)
                        .border_color(tokens.control.accent_tinted_rim)
                })
        })
        .when(!is_sel && row_idx % 2 == 1, |r| r.bg(zebra_bg))
        .when(!is_sel && clickable, move |r| {
            r.hover(move |s| s.bg(hover_bg))
        });

    for (col_idx, col) in columns.iter().enumerate() {
        let fg = if is_sel {
            if col_idx == 0 {
                tokens.control.selection_text
            } else {
                tokens.control.selection_text.opacity(0.82)
            }
        } else if col_idx == 0 {
            tokens.text.primary
        } else {
            tokens.text.secondary
        };

        let mut cell = div()
            .h_full()
            .px(px(10.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .overflow_hidden()
            .text_size(tokens.typography.body_sm)
            .font_weight(if col_idx == 0 {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(fg)
            .when(col.align_right, |c| c.justify_end())
            .when_some(col.width, |c, w| c.w(w).flex_shrink_0())
            .when(col.width.is_none(), |c| c.flex_1().min_w_0())
            .when_some(if col_idx == 0 { row.tag } else { None }, |c, tag| {
                c.child(TagDot::new(tag).on_selection(is_sel))
            });

        if let Some(custom) = row.custom_cells.get(&col_idx) {
            cell = cell.child(custom(is_sel, window, cx));
        } else {
            let text = row
                .cells
                .get(col_idx)
                .cloned()
                .unwrap_or_else(|| SharedString::from(""));
            cell = cell.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(col.align_right, |d| d.text_right())
                    .child(text),
            );
        }

        row_el = row_el.child(cell);
    }

    if clickable {
        let on_sel = on_select.clone();
        let on_multi = on_multi_select.clone();
        let cur_multi = selected_indices.clone();
        let anchor_ent = anchor_state.clone();
        row_el = row_el.on_click(move |ev: &ClickEvent, window, cx| {
            let mods = ev.modifiers();
            let toggle = mods.control || mods.platform;
            let shift = mods.shift;
            if let Some(ref multi_h) = on_multi {
                let anchor = *anchor_ent.read(cx);
                let (next_set, next_anchor) =
                    apply_multi_select(&cur_multi, anchor, row_idx, shift, toggle);
                anchor_ent.update(cx, |a, _| *a = Some(next_anchor));
                let still_selected = next_set.contains(&row_idx);
                multi_h(next_set, window, cx);
                if still_selected
                    && let Some(ref sel_h) = on_sel
                {
                    sel_h(row_idx, window, cx);
                }
            } else if let Some(ref sel_h) = on_sel {
                anchor_ent.update(cx, |a, _| *a = Some(row_idx));
                sel_h(row_idx, window, cx);
            }
        });
    }

    row_el.into_any_element()
}

impl RenderOnce for TableView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let radius = tokens.radius.card;
        let spec = tokens.corner(radius);
        let is_dark = tokens.mode.is_dark();
        let ctl_scale = 1.0 + (tokens.typography.scale.factor() - 1.0) * 0.75;
        let header_h = grid.snap_even(px(24.0 * ctl_scale));
        let row_h = grid.snap_even(px(26.0 * ctl_scale));
        let zebra_bg = if is_dark {
            gpui::Hsla::from(gpui::rgba(0xFFFFFF07))
        } else {
            gpui::Hsla::from(gpui::rgba(0x00000005))
        };

        let drag_state = window.use_keyed_state(
            ElementId::Name(format!("{}-col-drag", self.id).into()),
            cx,
            |_, _| ColumnDragState::default(),
        );
        let anchor_state = window.use_keyed_state(
            ElementId::Name(format!("{}-sel-anchor", self.id).into()),
            cx,
            |_, _| self.selected_index,
        );
        let focus_handle = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tbl-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        // Header Row (24pt × ctl_scale)
        let mut header = div()
            .h(header_h)
            .w_full()
            .bg(tokens.surface.l1_subtle)
            .border_b(hairline)
            .border_color(tokens.border.hairline)
            .flex()
            .flex_row()
            .items_center();

        for (col_idx, col) in self.columns.iter().enumerate() {
            let sort_dir = match self.sort_column {
                Some((s_idx, asc)) if s_idx == col_idx => Some(asc),
                _ => None,
            };
            let col_id = ElementId::Name(format!("{}-col-{}", self.id, col_idx).into());
            let on_sort = self.on_sort.clone();
            let chevron_color = tokens.text.secondary;
            let can_resize = self.resizable && col.width.is_some() && self.on_column_resize.is_some();

            let mut cell = div()
                .id(col_id)
                .relative()
                .h_full()
                .px(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .overflow_hidden()
                .text_size(tokens.typography.caption)
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens.text.secondary)
                .when(col_idx > 0, |c| {
                    c.border_l(hairline).border_color(tokens.border.subtle)
                })
                .when(col.align_right, |c| c.justify_end())
                .when_some(col.width, |c, w| c.w(w).flex_shrink_0())
                .when(col.width.is_none(), |c| c.flex_1().min_w_0())
                .when(on_sort.is_some(), |c| c.cursor_pointer())
                .child(div().min_w_0().truncate().child(col.title.clone()))
                .when_some(sort_dir, |c, asc| {
                    c.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let mut pb = PathBuilder::stroke(px(1.35));
                                if asc {
                                    pb.move_to(point(px(ox + w * 0.18), px(oy + h * 0.66)));
                                    pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.30)));
                                    pb.line_to(point(px(ox + w * 0.82), px(oy + h * 0.66)));
                                } else {
                                    pb.move_to(point(px(ox + w * 0.18), px(oy + h * 0.34)));
                                    pb.line_to(point(px(ox + w * 0.50), px(oy + h * 0.70)));
                                    pb.line_to(point(px(ox + w * 0.82), px(oy + h * 0.34)));
                                }
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, chevron_color);
                                }
                            },
                        )
                        .w(px(9.0))
                        .h(px(9.0))
                        .flex_shrink_0(),
                    )
                });

            if can_resize {
                let start_w = f32::from(col.width.unwrap_or(px(100.0)));
                let ds = drag_state.clone();
                cell = cell.child(
                    div()
                        .id(ElementId::Name(format!("{}-col-resize-{}", self.id, col_idx).into()))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(6.0))
                        .cursor_col_resize()
                        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            let sx = f32::from(ev.position.x);
                            ds.update(cx, |s, cx| {
                                s.dragging = Some((col_idx, sx, start_w));
                                cx.notify();
                            });
                            window.refresh();
                        }),
                );
            }

            if let Some(h) = on_sort {
                cell = cell.on_click(move |_, window, cx| h(col_idx, window, cx));
            }
            header = header.child(cell);
        }

        let row_count = self.rows.len();
        if anchor_state.read(cx).is_some_and(|a| a >= row_count) {
            anchor_state.update(cx, |a, _| {
                *a = if row_count == 0 {
                    None
                } else {
                    Some(row_count - 1)
                };
            });
        }
        let multi_mode = self.on_multi_select.is_some();
        let selected_index = self.selected_index.filter(|&i| i < row_count);
        let nav_current = if multi_mode {
            anchor_state
                .read(cx)
                .filter(|&a| a < row_count)
                .or_else(|| self.selected_indices.iter().next_back().copied().filter(|&i| i < row_count))
                .or(selected_index)
        } else {
            selected_index
        };
        let scroll_handle = match self.scroll_handle {
            Some(h) => h,
            None => window
                .use_keyed_state(
                    ElementId::Name(format!("{}-tbl-scroll", self.id).into()),
                    cx,
                    |_, _| UniformListScrollHandle::new(),
                )
                .read(cx)
                .clone(),
        };

        let body_el: AnyElement = if let Some(max_h) = self.max_height {
            let base_scroll = scroll_handle.0.borrow().base_handle.clone();
            let id_cl = self.id.clone();
            let rows_rc = Rc::new(self.rows);
            let cols_rc = Rc::new(self.columns.clone());
            let tokens_cl = tokens.clone();
            let sel_indices = self.selected_indices.clone();
            let anchor_cl = anchor_state.clone();
            let on_sel = self.on_select.clone();
            let on_multi = self.on_multi_select.clone();

            let ul = uniform_list(
                ElementId::Name(format!("{}-ul-body", self.id).into()),
                row_count,
                move |range: Range<usize>, window, cx| {
                    range
                        .filter_map(|row_idx| {
                            let row = rows_rc.get(row_idx)?;
                            let is_sel = if multi_mode {
                                sel_indices.contains(&row_idx)
                            } else {
                                selected_index == Some(row_idx) || sel_indices.contains(&row_idx)
                            };
                            Some(build_table_row(
                                &id_cl,
                                row_idx,
                                row,
                                &cols_rc,
                                is_sel,
                                row_h,
                                zebra_bg,
                                &tokens_cl,
                                &sel_indices,
                                &anchor_cl,
                                &on_sel,
                                &on_multi,
                                window,
                                cx,
                            ))
                        })
                        .collect()
                },
            )
            .track_scroll(&scroll_handle)
            .size_full();

            let natural_h = px(f32::from(row_h) * (row_count.max(1) as f32));
            let body_h = if f32::from(natural_h) < f32::from(max_h) {
                natural_h
            } else {
                max_h
            };

            div()
                .relative()
                .w_full()
                .h(body_h)
                .child(ul)
                .child(
                    OverlayScrollbar::vertical(&base_scroll)
                        .id(ElementId::Name(format!("{}-tbl-scrollbar", self.id).into())),
                )
                .into_any_element()
        } else {
            let mut body = div().w_full().flex().flex_col();
            for (row_idx, row) in self.rows.iter().enumerate() {
                let is_sel = if multi_mode {
                    self.selected_indices.contains(&row_idx)
                } else {
                    selected_index == Some(row_idx) || self.selected_indices.contains(&row_idx)
                };
                body = body.child(build_table_row(
                    &self.id,
                    row_idx,
                    row,
                    &self.columns,
                    is_sel,
                    row_h,
                    zebra_bg,
                    &tokens,
                    &self.selected_indices,
                    &anchor_state,
                    &self.on_select,
                    &self.on_multi_select,
                    window,
                    cx,
                ));
            }
            body.into_any_element()
        };

        let key_select = self.on_select.clone();
        let key_multi = self.on_multi_select.clone();
        let key_anchor = anchor_state;
        let key_scroll = scroll_handle.clone();
        let has_virtual = self.max_height.is_some();
        let ds_move = drag_state.clone();
        let ds_up = drag_state;
        let on_resize = self.on_column_resize;
        let col_mins: Vec<f32> = self.columns.iter().map(|c| f32::from(c.min_width)).collect();
        let focus_click = focus_handle.clone();
        let focus_tokens = tokens.clone();

        div()
            .id(self.id.clone())
            .track_focus(&focus_handle)
            .relative()
            .w_full()
            .rounded(radius)
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_click, cx);
            })
            .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
            .child(
                canvas(
                    |_, _, _| (),
                    move |_bounds, (), window, _| {
                        let dm = ds_move.clone();
                        let cb = on_resize.clone();
                        let mins = col_mins.clone();
                        window.on_mouse_event(
                            move |ev: &MouseMoveEvent, phase, window, cx| {
                                if phase != DispatchPhase::Capture {
                                    return;
                                }
                                let Some((col_idx, start_x, start_w)) = dm.read(cx).dragging else {
                                    return;
                                };
                                cx.stop_propagation();
                                if ev.pressed_button != Some(MouseButton::Left) {
                                    dm.update(cx, |s, cx| {
                                        s.dragging = None;
                                        cx.notify();
                                    });
                                    window.refresh();
                                    return;
                                }
                                if let Some(ref resize_h) = cb {
                                    let delta = f32::from(ev.position.x) - start_x;
                                    let raw_min = mins.get(col_idx).copied().unwrap_or(48.0);
                                    let min_w = if raw_min.is_finite() {
                                        raw_min.max(24.0)
                                    } else {
                                        48.0
                                    };
                                    let max_w = 640.0_f32.max(min_w).max(start_w);
                                    let next_w = (start_w + delta).clamp(min_w, max_w);
                                    resize_h(col_idx, px(next_w), window, cx);
                                }
                            },
                        );
                        let du = ds_up.clone();
                        window.on_mouse_event(
                            move |ev: &MouseUpEvent, phase, window, cx| {
                                if phase == DispatchPhase::Capture
                                    && ev.button == MouseButton::Left
                                    && du.read(cx).dragging.is_some()
                                {
                                    cx.stop_propagation();
                                    du.update(cx, |s, cx| {
                                        s.dragging = None;
                                        cx.notify();
                                    });
                                    window.refresh();
                                }
                            },
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if key_select.is_none() && key_multi.is_none() {
                    return;
                }
                if let Some(next) = next_nav_index(nav_current, row_count, ev.keystroke.key.as_str())
                {
                    cx.stop_propagation();
                    key_anchor.update(cx, |a, _| *a = Some(next));
                    if has_virtual {
                        key_scroll.scroll_to_item(next, gpui::ScrollStrategy::Nearest);
                    }
                    if let Some(ref mh) = key_multi {
                        let mut set = BTreeSet::new();
                        set.insert(next);
                        mh(set, window, cx);
                    }
                    if let Some(ref sh) = key_select {
                        sh(next, window, cx);
                    }
                }
            })
            .child(continuous_layer(
                spec,
                Some(tokens.surface.l1_content),
                None,
                None,
            ))
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(header)
                    .child(body_el),
            )
            .child(continuous_layer(
                spec,
                None,
                Some((tokens.border.hairline, hairline)),
                None,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::apply_multi_select;
    use std::collections::BTreeSet;

    #[test]
    fn multi_select_handles_single_toggle_and_shift_range() {
        let empty = BTreeSet::new();
        let (s1, a1) = apply_multi_select(&empty, None, 2, false, false);
        assert_eq!(s1, BTreeSet::from([2]));
        assert_eq!(a1, 2);

        let (s2, a2) = apply_multi_select(&s1, Some(a1), 5, true, false);
        assert_eq!(s2, BTreeSet::from([2, 3, 4, 5]));
        assert_eq!(a2, 2);

        let (s3, _) = apply_multi_select(&s2, Some(a2), 3, false, true);
        assert_eq!(s3, BTreeSet::from([2, 4, 5]));

        let (s4, _) = apply_multi_select(&s3, Some(a2), 7, false, true);
        assert_eq!(s4, BTreeSet::from([2, 4, 5, 7]));
    }
}
