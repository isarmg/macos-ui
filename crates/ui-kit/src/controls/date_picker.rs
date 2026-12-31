//! Pure Gregorian `CalendarDate`, inline month `Calendar`, and popover `DatePicker`.
//!
//! Zero external date-crate dependency: uses exact Sakamoto weekday arithmetic and full
//! Gregorian leap-year rules with localized weekday headers from [`ui_theme::UiLocale`].

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_base::Selectable;
use ui_theme::{ActiveThemeExt, CapsuleMetrics, ContinuousCornerSpec, ControlHeight, PhysicalPixelGrid};

use crate::controls::{Icon, IconName};
use crate::focus::apply_focus_ring;
use crate::overlay::{Popover, PopoverAnchor};
use crate::surface::{continuous_layer, interactive_continuous_layer, interactive_glass_layer};

/// Civil Gregorian calendar date (`year`, `month: 1..=12`, `day: 1..=31`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl CalendarDate {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) {
            return None;
        }
        let max_d = days_in_month(year, month);
        if day == 0 || day > max_d {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub fn format_iso(self) -> SharedString {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day).into()
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns `0 = Sunday ..= 6 = Saturday` via Sakamoto's Gregorian weekday algorithm.
pub fn weekday_sunday0(year: i32, month: u32, day: u32) -> usize {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 {
        year as i64 - 1
    } else {
        year as i64
    };
    let m_idx = (month.clamp(1, 12) - 1) as usize;
    ((y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + T[m_idx] + day as i64)
        .rem_euclid(7)) as usize
}

pub fn prev_year_month(year: i32, month: u32) -> (i32, u32) {
    if month <= 1 {
        (year.saturating_sub(1), 12)
    } else {
        (year, month - 1)
    }
}

pub fn next_year_month(year: i32, month: u32) -> (i32, u32) {
    if month >= 12 {
        (year.saturating_add(1), 1)
    } else {
        (year, month + 1)
    }
}

/// Inclusive Gregorian date range (`start <= end`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDateRange {
    pub start: CalendarDate,
    pub end: CalendarDate,
}

impl CalendarDateRange {
    pub fn new(a: CalendarDate, b: CalendarDate) -> Self {
        if a <= b {
            Self { start: a, end: b }
        } else {
            Self { start: b, end: a }
        }
    }

    pub fn contains(self, d: CalendarDate) -> bool {
        d >= self.start && d <= self.end
    }

    pub fn format_iso(self) -> SharedString {
        format!("{} → {}", self.start.format_iso(), self.end.format_iso()).into()
    }
}

/// 24-hour wall-clock time (`0..=23`, `0..=59`, `0..=59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl TimeOfDay {
    pub fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour: hour % 24,
            minute: minute % 60,
            second: second % 60,
        }
    }

    pub fn step_hour(self, delta: i32) -> Self {
        Self {
            hour: (self.hour as i32 + delta).rem_euclid(24) as u8,
            ..self
        }
    }

    pub fn step_minute(self, delta: i32) -> Self {
        Self {
            minute: (self.minute as i32 + delta).rem_euclid(60) as u8,
            ..self
        }
    }

    pub fn step_second(self, delta: i32) -> Self {
        Self {
            second: (self.second as i32 + delta).rem_euclid(60) as u8,
            ..self
        }
    }

    pub fn format(self, show_seconds: bool) -> SharedString {
        if show_seconds {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second).into()
        } else {
            format!("{:02}:{:02}", self.hour, self.minute).into()
        }
    }
}

type DateSelectHandler = Rc<dyn Fn(CalendarDate, &mut Window, &mut App)>;
type DateRangeHandler = Rc<dyn Fn(CalendarDateRange, &mut Window, &mut App)>;
type TimeSelectHandler = Rc<dyn Fn(TimeOfDay, &mut Window, &mut App)>;

/// Inline macOS 27 Gregorian month grid calendar (supports single date or range highlight).
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    selected: CalendarDate,
    range: Option<CalendarDateRange>,
    today: Option<CalendarDate>,
    on_select: Option<DateSelectHandler>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>, selected: CalendarDate) -> Self {
        Self {
            id: id.into(),
            selected,
            range: None,
            today: None,
            on_select: None,
        }
    }

    pub fn range(mut self, range: CalendarDateRange) -> Self {
        self.range = Some(range);
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();

        let view_ym = window.use_keyed_state(
            ElementId::Name(format!("{}-cal-ym", self.id).into()),
            cx,
            |_, _| (self.selected, (self.selected.year, self.selected.month)),
        );
        if view_ym.read(cx).0 != self.selected {
            let sel = self.selected;
            view_ym.update(cx, |s, _| {
                s.0 = sel;
                s.1 = (sel.year, sel.month);
            });
        }
        let (year, month) = view_ym.read(cx).1;
        let first_wd = weekday_sunday0(year, month, 1);
        let month_days = days_in_month(year, month);
        let (py, pm) = prev_year_month(year, month);
        let prev_days = days_in_month(py, pm);
        let (ny, nm) = next_year_month(year, month);

        let nav_spec = ContinuousCornerSpec::circle(px(24.0));
        let day_spec = ContinuousCornerSpec::circle(px(28.0));

        let ym_prev = view_ym.clone();
        let ym_next = view_ym.clone();
        let ym_today = view_ym.clone();
        let ym_cell = view_ym;
        let today_date = self.today.unwrap_or(self.selected);
        let on_sel_today = self.on_select.clone();

        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pb(px(6.0))
            .child(
                div()
                    .id(ElementId::Name(format!("{}-prev-m", self.id).into()))
                    .relative()
                    .w(px(24.0))
                    .h(px(24.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s)
                    .child(interactive_continuous_layer(
                        nav_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        false,
                        None,
                        None,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::ChevronLeft).size(px(12.0)).color(tokens.text.secondary)),
                    )
                    .on_click(move |_, _, cx| {
                        ym_prev.update(cx, |s, cx| {
                            s.1 = prev_year_month(s.1.0, s.1.1);
                            cx.notify();
                        });
                    }),
            )
            .child(
                div()
                    .text_size(tokens.typography.body)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.primary)
                    .child(format!(
                        "{}{}{:02}{}",
                        year, tokens.locale.year_suffix, month, tokens.locale.month_suffix
                    )),
            )
            .child(
                div()
                    .id(ElementId::Name(format!("{}-next-m", self.id).into()))
                    .relative()
                    .w(px(24.0))
                    .h(px(24.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s)
                    .child(interactive_continuous_layer(
                        nav_spec,
                        gpui::transparent_black(),
                        tokens.control.fill_ghost_hover,
                        false,
                        None,
                        None,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::ChevronRight).size(px(12.0)).color(tokens.text.secondary)),
                    )
                    .on_click(move |_, _, cx| {
                        ym_next.update(cx, |s, cx| {
                            s.1 = next_year_month(s.1.0, s.1.1);
                            cx.notify();
                        });
                    }),
            );

        let mut weekday_row = div().w_full().flex().flex_row().pb(px(4.0));
        for wd in tokens.locale.weekdays_short {
            weekday_row = weekday_row.child(
                div()
                    .w(px(30.0))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(tokens.typography.caption1)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text.tertiary)
                    .child(wd),
            );
        }

        let mut grid_rows = div().w_full().flex().flex_col().gap(px(2.0));
        for week in 0..6usize {
            let mut row = div().w_full().flex().flex_row();
            for dow in 0..7usize {
                let cell_idx = week * 7 + dow;
                let (cell_date, in_month) = if cell_idx < first_wd {
                    let d = prev_days - (first_wd - 1 - cell_idx) as u32;
                    (CalendarDate { year: py, month: pm, day: d }, false)
                } else if cell_idx < first_wd + month_days as usize {
                    let d = (cell_idx - first_wd + 1) as u32;
                    (CalendarDate { year, month, day: d }, true)
                } else {
                    let d = (cell_idx - first_wd - month_days as usize + 1) as u32;
                    (CalendarDate { year: ny, month: nm, day: d }, false)
                };

                let is_range_edge = self
                    .range
                    .is_some_and(|r| cell_date == r.start || cell_date == r.end);
                let is_in_range = self.range.is_some_and(|r| r.contains(cell_date));
                let is_selected = if self.range.is_some() {
                    is_range_edge
                } else {
                    cell_date == self.selected
                };
                let is_today = self.today == Some(cell_date);
                let (bg, rim, fg) = if is_selected {
                    if is_dark {
                        (
                            tokens.control.accent_tinted_bg,
                            Some((tokens.control.accent_tinted_rim, hairline)),
                            tokens.control.accent_tinted_text,
                        )
                    } else {
                        (tokens.control.accent, None, tokens.text.on_accent)
                    }
                } else if is_in_range {
                    (
                        tokens.control.accent_tinted_bg.opacity(if is_dark { 0.55 } else { 0.75 }),
                        None,
                        tokens.control.accent_tinted_text,
                    )
                } else {
                    (
                        gpui::transparent_black(),
                        if is_today {
                            Some((tokens.control.accent.opacity(0.45), hairline))
                        } else {
                            None
                        },
                        if in_month {
                            tokens.text.primary
                        } else {
                            tokens.text.disabled
                        },
                    )
                };
                let hover_bg = if is_selected {
                    bg
                } else {
                    tokens.control.fill_ghost_hover
                };
                let on_sel = self.on_select.clone();
                let cid = ElementId::Name(
                    format!("{}-d-{}-{}-{}", self.id, cell_date.year, cell_date.month, cell_date.day)
                        .into(),
                );

                row = row.child(
                    div()
                        .w(px(30.0))
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .id(cid)
                                .relative()
                                .w(px(26.0))
                                .h(px(26.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s)
                                .child(interactive_continuous_layer(
                                    day_spec, bg, hover_bg, false, rim, None,
                                ))
                                .child(
                                    div()
                                        .relative()
                                        .text_size(tokens.typography.caption)
                                        .font_weight(if is_selected || is_today {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(fg)
                                        .child(format!("{}", cell_date.day)),
                                )
                                .on_click({
                                    let ym_c = ym_cell.clone();
                                    move |_, window, cx| {
                                        if !in_month {
                                            ym_c.update(cx, |s, cx| {
                                                s.1 = (cell_date.year, cell_date.month);
                                                cx.notify();
                                            });
                                        }
                                        if let Some(ref h) = on_sel {
                                            h(cell_date, window, cx);
                                        }
                                    }
                                }),
                        ),
                );
            }
            grid_rows = grid_rows.child(row);
        }

        let footer = div()
            .w_full()
            .pt(px(6.0))
            .mt(px(4.0))
            .border_t(hairline)
            .border_color(tokens.border.subtle)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(tokens.typography.caption1)
                    .text_color(tokens.text.tertiary)
                    .child(self.selected.format_iso()),
            )
            .child(
                div()
                    .id(ElementId::Name(format!("{}-today", self.id).into()))
                    .px(px(8.0))
                    .py(px(2.0))
                    .cursor_pointer()
                    .text_size(tokens.typography.caption1)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.control.accent_tinted_text)
                    .child(tokens.locale.today)
                    .on_click(move |_, window, cx| {
                        ym_today.update(cx, |s, cx| {
                            s.1 = (today_date.year, today_date.month);
                            cx.notify();
                        });
                        if let Some(ref h) = on_sel_today {
                            h(today_date, window, cx);
                        }
                    }),
            );

        div()
            .w(px(222.0))
            .p(px(6.0))
            .flex()
            .flex_col()
            .child(header)
            .child(weekday_row)
            .child(grid_rows)
            .child(footer)
    }
}

/// Compact macOS 27 `DatePicker` trigger button opening an anchored [`Calendar`] popover.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    value: CalendarDate,
    today: Option<CalendarDate>,
    height: ControlHeight,
    on_change: Option<DateSelectHandler>,
}

impl DatePicker {
    pub fn new(id: impl Into<ElementId>, value: CalendarDate, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            value,
            today: None,
            height,
            on_change: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let label = self.value.format_iso();
        let selected = self.value;
        let today = self.today;
        let on_change = self.on_change;
        let cal_id = ElementId::Name(format!("{}-cal", self.id).into());
        let trigger_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let focus_tokens = tokens.clone();

        Popover::new(self.id)
            .anchor(PopoverAnchor::TopLeft)
            .arrow(true)
            .trigger_with(move |is_open, _, _| {
                let bg = if is_open {
                    tokens.glass.platter_hover_bg
                } else {
                    tokens.glass.platter_bg
                };
                gpui_base::Button::new(trigger_id)
                    .open(is_open)
                    .accessibility_label(label.clone())
                    .relative()
                    .h(height)
                    .px(px(10.0))
                    .rounded(radius)
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.0))
                    .hover(|s| s)
                    .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    .child(interactive_glass_layer(
                        spec,
                        bg,
                        bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_bottom_shade,
                        if is_open {
                            tokens.control.input_border_focus
                        } else {
                            tokens.glass.platter_outer_rim
                        },
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::Clock).size(px(13.0)).color(tokens.text.secondary)),
                    )
                    .child(
                        div()
                            .relative()
                            .text_size(metrics.text_size)
                            .text_color(tokens.text.primary)
                            .child(label),
                    )
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::ChevronDown).size(px(10.0)).color(tokens.text.tertiary)),
                    )
                    .into_any_element()
            })
            .content(move |pop_state, _, cx| {
                let pop_ent = cx.entity().clone();
                let on_ch = on_change.clone();
                let mut cal = Calendar::new(cal_id, selected);
                if let Some(t) = today {
                    cal = cal.today(t);
                }
                cal = cal.on_select(move |date, window, cx| {
                    if let Some(ref h) = on_ch {
                        h(date, window, cx);
                    }
                    pop_ent.update(cx, |st, cx| st.dismiss(window, cx));
                });
                let _ = pop_state;
                div()
                    .relative()
                    .child(continuous_layer(
                        tokens.corner(tokens.radius.popover),
                        None,
                        None,
                        None,
                    ))
                    .child(cal)
                    .into_any_element()
            })
    }
}

/// Two-click `DateRangePicker` trigger opening an anchored range-highlighting [`Calendar`].
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    value: CalendarDateRange,
    today: Option<CalendarDate>,
    height: ControlHeight,
    on_change: Option<DateRangeHandler>,
}

impl DateRangePicker {
    pub fn new(id: impl Into<ElementId>, value: CalendarDateRange, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            value,
            today: None,
            height,
            on_change: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(CalendarDateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let label = self.value.format_iso();
        let current = self.value;
        let today = self.today;
        let on_change = self.on_change;
        let anchor_pick = window
            .use_keyed_state(
                ElementId::Name(format!("{}-rng-anchor", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new(Option::<CalendarDate>::None)),
            )
            .read(cx)
            .clone();
        let anchor_reset = anchor_pick.clone();
        let focus_tokens = tokens.clone();
        let trigger_id = ElementId::Name(format!("{}-rng-trigger", self.id).into());
        let cal_id = ElementId::Name(format!("{}-rng-cal", self.id).into());

        Popover::new(self.id)
            .anchor(PopoverAnchor::TopLeft)
            .arrow(true)
            .trigger_with(move |is_open, _, _| {
                if !is_open {
                    anchor_reset.set(None);
                }
                let bg = if is_open {
                    tokens.glass.platter_hover_bg
                } else {
                    tokens.glass.platter_bg
                };
                gpui_base::Button::new(trigger_id)
                    .open(is_open)
                    .accessibility_label(label.clone())
                    .relative()
                    .h(height)
                    .px(px(10.0))
                    .rounded(radius)
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.0))
                    .hover(|s| s)
                    .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    .child(interactive_glass_layer(
                        spec,
                        bg,
                        bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_bottom_shade,
                        if is_open {
                            tokens.control.input_border_focus
                        } else {
                            tokens.glass.platter_outer_rim
                        },
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::Clock).size(px(13.0)).color(tokens.text.secondary)),
                    )
                    .child(
                        div()
                            .relative()
                            .text_size(metrics.text_size)
                            .text_color(tokens.text.primary)
                            .child(label),
                    )
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::ChevronDown).size(px(10.0)).color(tokens.text.tertiary)),
                    )
                    .into_any_element()
            })
            .content(move |_, _, cx| {
                let pop_ent = cx.entity().clone();
                let on_ch = on_change.clone();
                let anch = anchor_pick.clone();
                let pending = anch.get();
                let display_range = match pending {
                    Some(start) => CalendarDateRange::new(start, start),
                    None => current,
                };
                let mut cal = Calendar::new(cal_id, display_range.start).range(display_range);
                if let Some(t) = today {
                    cal = cal.today(t);
                }
                cal = cal.on_select(move |clicked, window, cx| {
                    if let Some(first) = anch.get() {
                        anch.set(None);
                        if let Some(ref h) = on_ch {
                            h(CalendarDateRange::new(first, clicked), window, cx);
                        }
                        pop_ent.update(cx, |st, cx| st.dismiss(window, cx));
                    } else {
                        anch.set(Some(clicked));
                        pop_ent.update(cx, |_, cx| cx.notify());
                    }
                });
                cal.into_any_element()
            })
    }
}

/// Compact 24-hour `TimePicker` trigger opening a steppable `HH:MM(:SS)` popover.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    value: TimeOfDay,
    show_seconds: bool,
    height: ControlHeight,
    on_change: Option<TimeSelectHandler>,
}

impl TimePicker {
    pub fn new(id: impl Into<ElementId>, value: TimeOfDay, height: ControlHeight) -> Self {
        Self {
            id: id.into(),
            value,
            show_seconds: false,
            height,
            on_change: None,
        }
    }

    pub fn show_seconds(mut self, show: bool) -> Self {
        self.show_seconds = show;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(TimeOfDay, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let metrics = CapsuleMetrics::resolve(self.height, grid);
        let height = metrics.height;
        let radius = self.height.radius(&tokens.radius);
        let spec = tokens.corner(radius);
        let val = self.value;
        let show_sec = self.show_seconds;
        let label = val.format(show_sec);
        let on_change = self.on_change;
        let trigger_id = ElementId::Name(format!("{}-tp-trigger", self.id).into());
        let id_str = format!("{}", self.id);
        let tokens_pop = tokens.clone();
        let focus_tokens = tokens.clone();

        Popover::new(self.id)
            .anchor(PopoverAnchor::TopLeft)
            .arrow(true)
            .trigger_with(move |is_open, _, _| {
                let bg = if is_open {
                    tokens.glass.platter_hover_bg
                } else {
                    tokens.glass.platter_bg
                };
                gpui_base::Button::new(trigger_id)
                    .open(is_open)
                    .accessibility_label(label.clone())
                    .relative()
                    .h(height)
                    .px(px(10.0))
                    .rounded(radius)
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .hover(|s| s)
                    .focus_visible(move |s| apply_focus_ring(s, &focus_tokens))
                    .child(interactive_glass_layer(
                        spec,
                        bg,
                        bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_hover_bg,
                        tokens.glass.platter_bottom_shade,
                        if is_open {
                            tokens.control.input_border_focus
                        } else {
                            tokens.glass.platter_outer_rim
                        },
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                        false,
                    ))
                    .child(
                        div()
                            .relative()
                            .child(Icon::new(IconName::Clock).size(px(13.0)).color(tokens.text.secondary)),
                    )
                    .child(
                        div()
                            .relative()
                            .text_size(metrics.text_size)
                            .text_color(tokens.text.primary)
                            .child(label),
                    )
                    .into_any_element()
            })
            .content(move |_, _, _| {
                let btn_spec = tokens_pop.corner(px(6.0));
                let step_col = |col_id: &str,
                                title: &'static str,
                                num: u8,
                                on_up: TimeOfDay,
                                on_dn: TimeOfDay| {
                    let up_h = on_change.clone();
                    let dn_h = on_change.clone();
                    div()
                        .w(px(52.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(tokens_pop.typography.caption1)
                                .text_color(tokens_pop.text.tertiary)
                                .child(title),
                        )
                        .child(
                            div()
                                .id(ElementId::Name(format!("{}-{}-up", id_str, col_id).into()))
                                .relative()
                                .w(px(36.0))
                                .h(px(22.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s)
                                .child(interactive_continuous_layer(
                                    btn_spec,
                                    gpui::transparent_black(),
                                    tokens_pop.control.fill_ghost_hover,
                                    false,
                                    None,
                                    None,
                                ))
                                .child(
                                    div().relative().child(
                                        Icon::new(IconName::ChevronUp)
                                            .size(px(10.0))
                                            .color(tokens_pop.text.secondary),
                                    ),
                                )
                                .on_click(move |_, w, cx| {
                                    if let Some(ref h) = up_h {
                                        h(on_up, w, cx);
                                    }
                                }),
                        )
                        .child(
                            div()
                                .w(px(42.0))
                                .h(px(30.0))
                                .relative()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(continuous_layer(
                                    btn_spec,
                                    Some(tokens_pop.control.accent_tinted_bg),
                                    Some((tokens_pop.control.accent_tinted_rim, hairline)),
                                    None,
                                ))
                                .child(
                                    div()
                                        .relative()
                                        .text_size(tokens_pop.typography.subheading)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(tokens_pop.control.accent_tinted_text)
                                        .child(format!("{:02}", num)),
                                ),
                        )
                        .child(
                            div()
                                .id(ElementId::Name(format!("{}-{}-dn", id_str, col_id).into()))
                                .relative()
                                .w(px(36.0))
                                .h(px(22.0))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s)
                                .child(interactive_continuous_layer(
                                    btn_spec,
                                    gpui::transparent_black(),
                                    tokens_pop.control.fill_ghost_hover,
                                    false,
                                    None,
                                    None,
                                ))
                                .child(
                                    div().relative().child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(10.0))
                                            .color(tokens_pop.text.secondary),
                                    ),
                                )
                                .on_click(move |_, w, cx| {
                                    if let Some(ref h) = dn_h {
                                        h(on_dn, w, cx);
                                    }
                                }),
                        )
                };

                let mut row = div()
                    .p(px(8.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(step_col(
                        "hr",
                        tokens_pop.locale.hour_short,
                        val.hour,
                        val.step_hour(1),
                        val.step_hour(-1),
                    ))
                    .child(
                        div()
                            .pt(px(14.0))
                            .text_size(tokens_pop.typography.subheading)
                            .text_color(tokens_pop.text.tertiary)
                            .child(":"),
                    )
                    .child(step_col(
                        "min",
                        tokens_pop.locale.minute_short,
                        val.minute,
                        val.step_minute(1),
                        val.step_minute(-1),
                    ));

                if show_sec {
                    row = row
                        .child(
                            div()
                                .pt(px(14.0))
                                .text_size(tokens_pop.typography.subheading)
                                .text_color(tokens_pop.text.tertiary)
                                .child(":"),
                        )
                        .child(step_col(
                            "sec",
                            tokens_pop.locale.second_short,
                            val.second,
                            val.step_second(1),
                            val.step_second(-1),
                        ));
                }

                row.into_any_element()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_math_handles_leap_years_and_weekdays() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2025));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert!(CalendarDate::new(2026, 2, 29).is_none());
        assert!(CalendarDate::new(2024, 2, 29).is_some());
        // 2026-01-01 is Thursday (4)
        assert_eq!(weekday_sunday0(2026, 1, 1), 4);
        assert_eq!(prev_year_month(2026, 1), (2025, 12));
        assert_eq!(next_year_month(2026, 12), (2027, 1));

        let a = CalendarDate::new(2026, 12, 30).unwrap();
        let b = CalendarDate::new(2026, 12, 20).unwrap();
        let range = CalendarDateRange::new(a, b);
        assert_eq!(range.start, b);
        assert_eq!(range.end, a);
        assert!(range.contains(CalendarDate::new(2026, 12, 25).unwrap()));

        let t = TimeOfDay::new(23, 59, 0);
        assert_eq!(t.step_hour(1), TimeOfDay::new(0, 59, 0));
        assert_eq!(t.step_minute(2), TimeOfDay::new(23, 1, 0));
        assert_eq!(t.format(false).as_ref(), "23:59");
    }
}
