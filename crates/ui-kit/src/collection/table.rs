//! Apple macOS 27 alternating zebra-striped `TableView` (`NSTableView`).
//!
//! Features `26px` relaxed row height, physical-pixel hairline column dividers,
//! alternating subtle zebra stripes, crisp GPU vector sort chevron (`PathBuilder`),
//! optional Finder Tag dot per row, and automatic Active Accent → Inactive gray desaturation.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div,
    point, prelude::FluentBuilder, px,
};
use ui_theme::{ActiveThemeExt, PhysicalPixelGrid};

use crate::controls::{FinderTagColor, TagDot};
use crate::surface::continuous_layer;

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub title: SharedString,
    pub width: Option<Pixels>,
    pub align_right: bool,
}

impl TableColumn {
    pub fn flex(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: None,
            align_right: false,
        }
    }

    pub fn fixed(title: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            title: title.into(),
            width: Some(width),
            align_right: false,
        }
    }

    pub fn align_right(mut self) -> Self {
        self.align_right = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct TableRow {
    pub id: SharedString,
    pub cells: Vec<SharedString>,
    pub tag: Option<FinderTagColor>,
}

impl TableRow {
    pub fn new(
        id: impl Into<SharedString>,
        cells: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            tag: None,
        }
    }

    /// Attaches an optional macOS Finder Tag colored dot to the leading column of this row.
    pub fn tag(mut self, tag: FinderTagColor) -> Self {
        self.tag = Some(tag);
        self
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TableView {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    selected_index: Option<usize>,
    sort_column: Option<(usize, bool)>, // (col_idx, ascending)
    on_select: Option<SelectHandler>,
    on_sort: Option<SortHandler>,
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
            sort_column: None,
            on_select: None,
            on_sort: None,
        }
    }

    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    pub fn sort_column(mut self, col_idx: usize, ascending: bool) -> Self {
        self.sort_column = Some((col_idx, ascending));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_sort(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }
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

            let mut cell = div()
                .id(col_id)
                .h_full()
                .px(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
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
                .child(col.title.clone())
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

            if let Some(h) = on_sort {
                cell = cell.on_click(move |_, window, cx| h(col_idx, window, cx));
            }
            header = header.child(cell);
        }

        // Data Rows (26px relaxed macOS 27 height)
        let mut body = div().w_full().flex().flex_col();
        for (row_idx, row) in self.rows.iter().enumerate() {
            let is_sel = self.selected_index == Some(row_idx);
            let row_id = ElementId::Name(format!("{}-row-{}", self.id, row.id).into());
            let on_select = self.on_select.clone();
            let hover_bg = tokens.control.selection_hover_bg;

            let mut row_el = div()
                .id(row_id)
                .h(row_h)
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .cursor_pointer()
                .when(is_sel, |r| {
                    r.bg(tokens.control.selection_bg)
                        .text_color(tokens.control.selection_text)
                })
                .when(!is_sel && row_idx % 2 == 1, |r| r.bg(zebra_bg))
                .when(!is_sel, move |r| r.hover(move |s| s.bg(hover_bg)));

            for (col_idx, col) in self.columns.iter().enumerate() {
                let text = row
                    .cells
                    .get(col_idx)
                    .cloned()
                    .unwrap_or_else(|| SharedString::from(""));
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

                row_el = row_el.child(
                    div()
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
                        })
                        .child(text),
                );
            }

            if let Some(h) = on_select {
                row_el = row_el.on_click(move |_, window, cx| h(row_idx, window, cx));
            }
            body = body.child(row_el);
        }

        div()
            .relative()
            .w_full()
            .rounded(radius)
            .overflow_hidden()
            .child(continuous_layer(
                spec,
                Some(tokens.surface.l1_content),
                Some((tokens.border.hairline, hairline)),
                None,
            ))
            .child(div().relative().w_full().flex().flex_col().child(header).child(body))
    }
}
