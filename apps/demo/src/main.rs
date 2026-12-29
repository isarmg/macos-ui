#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Focus Desk — Authentic macOS 27 Desktop Sample (`apps/demo`).
//!
//! Architecture & visual hierarchy:
//! - Transparent frameless pure Hardware G⁴ (`1.8243R`, `26pt`) outer window contour.
//! - Full-height concentric Floating Liquid Glass sidebar (`236px`, `8px` pad) hosting macOS
//!   Traffic Lights, unified GPU vector icons, Finder tags, and a concentric progress footer card.
//! - Unified 52px flat macOS toolbar integrated seamlessly over the solid L1 workspace (SearchField,
//!   Sun/Moon circular theme toggle, restrained `+ 新建` action, full caption drag & double-click zoom).
//! - Clean 3-column master-detail task workbench + authentic macOS System Settings appearance page
//!   with visual Light/Dark/Auto mini-window thumbnails and exact circular Apple Accent swatches.

use gpui::{
    AnyElement, App, AppContext, Background, BorrowAppContext, Bounds, Context, Entity, FocusHandle,
    Focusable, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Window, WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowOptions, canvas,
    div, point, prelude::FluentBuilder, px, rgba, size,
};
use gpui_base::input::InputState;
use ui_kit::surface::{
    concentric_liquid_glass_layer, continuous_layer, interactive_continuous_layer,
    interactive_glass_layer, l1_card, scroll_edge_overlay, sidebar_background,
};
use ui_kit::{
    AppIconStyle, Badge, Button, Checkbox, CheckboxState, CircularProgress, FinderTagColor,
    FormAvatar, FormRow, FormSection, Icon, IconName, IconWeight, Modal, ModalHandle,
    OverlayScrollbar, OverlayScrollbarMode, ProgressBar, SegmentItem, SegmentedControl, Separator,
    SidebarStyle, Slider, Switch, TagDot, TextField, ToastBanner, Tooltip, TrafficLights,
};
use ui_platform::{PlatformContext, WindowControlsPlacement};
use ui_theme::{
    AccentColor, ActiveThemeExt, AppearanceMode, ContinuousCornerSpec, ControlHeight, GlassClarity,
    PhysicalPixelGrid, ThemeState, ThemeTokens,
};

fn chosen_height(px:u32)->ControlHeight { ControlHeight::new(px).expect("application-supplied height") }

include!(concat!(env!("OUT_DIR"), "/embedded_fonts.rs"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavSection {
    All,
    Active,
    Completed,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppearanceChoice {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarIcon {
    Inbox,
    Clock,
    CheckCircle,
    Sliders,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OuterRimStyle {
    Specular,
    Crisp,
    Borderless,
}

#[derive(Debug, Clone)]
struct TaskItem {
    id: u64,
    title: SharedString,
    note: SharedString,
    tag: FinderTagColor,
    completed: bool,
    pinned: bool,
    progress: f32,
}

struct ToastNotice {
    title: SharedString,
    body: SharedString,
}

struct DemoApp {
    focus: FocusHandle,
    nav: NavSection,
    tag_filter: Option<FinderTagColor>,
    tasks: Vec<TaskItem>,
    next_id: u64,
    selected_task_id: Option<u64>,

    search_input: Entity<InputState>,
    quick_add_input: Entity<InputState>,
    modal_title_input: Entity<InputState>,
    modal_note_input: Entity<InputState>,
    modal_tag: FinderTagColor,
    modal_handle: ModalHandle,
    delete_modal_handle: ModalHandle,
    delete_cancel_focus: FocusHandle,
    delete_confirm_focus: FocusHandle,
    pending_delete_id: Option<u64>,

    search_query: String,
    list_scroll: ScrollHandle,
    inspector_scroll: ScrollHandle,
    settings_scroll: ScrollHandle,
    toast: Option<ToastNotice>,

    appearance: AppearanceChoice,
    outer_radius: f32,
    outer_rim: OuterRimStyle,
    sidebar_style: SidebarStyle,
    glass_frost: f32,

    _subscriptions: Vec<Subscription>,
}

const DEMO_TAGS: &[(FinderTagColor, &str)] = &[
    (FinderTagColor::Blue, "开发"),
    (FinderTagColor::Orange, "设计"),
    (FinderTagColor::Green, "发布"),
    (FinderTagColor::Purple, "研究"),
    (FinderTagColor::Red, "紧急"),
];

/// GPUI's line clamp is paragraph-scoped. Collapse whitespace only in
/// compact previews so an arbitrary number of user line breaks cannot
/// inflate a list row. The task data and inspector retain the original text.
fn task_preview(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tag_label(tag: FinderTagColor) -> &'static str {
    DEMO_TAGS
        .iter()
        .find(|(t, _)| *t == tag)
        .map(|(_, label)| *label)
        .unwrap_or("常规")
}

fn accent_swatch_color(accent: AccentColor, is_dark: bool) -> Hsla {
    ui_theme::accent_swatch(accent, if is_dark { AppearanceMode::Dark } else { AppearanceMode::Light })
}

fn drag_spacer() -> gpui::Div {
    div()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
        .on_mouse_down(MouseButton::Left, |event, window, cx| {
            if event.click_count == 2 {
                PlatformContext::global(cx).toggle_maximize(window);
                cx.stop_propagation();
            }
        })
}

fn g4_corners_fill_layer(
    spec: ContinuousCornerSpec,
    fill: impl Into<Background>,
    tl: bool,
    tr: bool,
    br: bool,
    bl: bool,
) -> AnyElement {
    let fill: Background = fill.into();
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if !fill.is_transparent()
                && let Some(path) = spec.build_corners_fill_path(bounds, tl, tr, br, bl)
            {
                window.paint_path(path, fill);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn render_vector_icon(icon: SidebarIcon, color: Hsla) -> AnyElement {
    let name = match icon {
        SidebarIcon::Inbox => IconName::Inbox,
        SidebarIcon::Clock => IconName::Clock,
        SidebarIcon::CheckCircle => IconName::CheckCircle,
        SidebarIcon::Sliders => IconName::Sliders,
    };
    Icon::new(name)
        .size(px(15.0))
        .weight(IconWeight::Regular)
        .color(color)
        .into_any_element()
}

fn render_theme_icon(is_dark: bool, color: Hsla) -> AnyElement {
    let name = if is_dark { IconName::Sun } else { IconName::Moon };
    Icon::new(name)
        .size(px(14.0))
        .weight(IconWeight::Regular)
        .color(color)
        .into_any_element()
}

impl DemoApp {
    fn effective_outer_radius(&self, window: &Window) -> Pixels {
        if !window.is_maximized() && !window.is_fullscreen() {
            px(self.outer_radius)
        } else {
            px(0.0)
        }
    }

    fn sync_window_frame(window: &mut Window, cx: &mut App) {
        let is_dark = cx.theme_tokens().mode.is_dark();
        let is_active = cx.theme_tokens().activity.is_active();
        PlatformContext::global(cx).apply_transparent_custom_frame(window, is_dark, is_active);
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_backdrop_translucent(false, cx);
        });
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = window.appearance();
        let launch_mode = AppearanceMode::from_launch_args(std::env::args());
        let active = window.is_window_active();
        cx.update_global::<ThemeState, _>(|theme, cx| {
            if let Some(mode) = launch_mode {
                theme.set_appearance(mode, false, cx);
            } else {
                theme.sync_system_appearance(appearance, cx);
            }
            theme.set_window_active(active, cx);
        });
        Self::sync_window_frame(window, cx);
        let glass_frost = cx.theme_tokens().glass_frost;

        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索任务…"));
        let quick_add_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("添加新任务，例如：完成 UI 细节走查…"));
        let modal_title_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入任务标题…"));
        let modal_note_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("添加简短备注或上下文（可选）…"));

        let sub_activation = cx.observe_window_activation(window, |_this, window, cx| {
            let active = window.is_window_active();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.set_window_active(active, cx);
            });
            Self::sync_window_frame(window, cx);
            cx.notify();
        });

        let sub_appearance = cx.observe_window_appearance(window, |_this, window, cx| {
            let appearance = window.appearance();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.sync_system_appearance(appearance, cx);
            });
            Self::sync_window_frame(window, cx);
            cx.notify();
        });

        let sub_display = cx.observe_window_display(window, |_this, _window, cx| {
            cx.notify();
        });

        let sub_search = cx.observe(&search_input, |this, input, cx| {
            this.search_query = input.read(cx).value().to_string();
            cx.notify();
        });

        let sub_theme = cx.observe_global::<ThemeState>(|_this, cx| {
            cx.notify();
        });

        let mut tasks = vec![
            TaskItem {
                id: 1,
                title: "同心悬浮液态玻璃侧边栏与纯硬件 G⁴ 窗口".into(),
                note: "悬浮侧边栏严格按法向等距内偏对齐外框，底板为统一纯净平铺表面。".into(),
                tag: FinderTagColor::Blue,
                completed: false,
                pinned: true,
                progress: 0.75,
            },
            TaskItem {
                id: 2,
                title: "三栏主从工作台与细节检视面板".into(),
                note: "点击任意任务即可在右侧实时调整进度、置顶状态与 Finder 彩色标签。".into(),
                tag: FinderTagColor::Orange,
                completed: false,
                pinned: false,
                progress: 0.50,
            },
            TaskItem {
                id: 3,
                title: "体验 macOS 系统设置风格外观面板".into(),
                note: "在左下角「外观与窗口」可切换浅色/深色/自动缩略图、7 种强调色与外框圆角半径。".into(),
                tag: FinderTagColor::Purple,
                completed: false,
                pinned: false,
                progress: 0.25,
            },
            TaskItem {
                id: 4,
                title: "独立单文件 Windows 11 Release 可执行程序".into(),
                note: "内嵌 Apple SF Pro / SF Mono 原生字体；中英文混排清晰对齐。".into(),
                tag: FinderTagColor::Green,
                completed: true,
                pinned: false,
                progress: 1.0,
            },
        ];
        // Opt-in sample for testing real text/layout behavior at compact
        // window sizes. The live application uses the same widgets and data
        // model as a title/remark entered through its normal creation dialog.
        if std::env::args().any(|arg| arg == "--layout-stress") {
            tasks[0].title = "跨平台视觉验收 / Responsive CJK and English project — VeryLongIdentifierWithoutWhitespace_12345678901234567890".into();
            tasks[0].note = (0..12).map(|n| format!("第{}项：确认中文、日本語、한글、English和数字在窄窗口中仍完整可读。 Verify spacing, wrapping, navigation, and scroll boundaries.", n+1)).collect::<Vec<_>>().join("\n").into();
        }

        Self {
            focus,
            nav: NavSection::All,
            tag_filter: None,
            tasks,
            next_id: 5,
            selected_task_id: Some(1),
            search_input,
            quick_add_input,
            modal_title_input,
            modal_note_input,
            modal_tag: FinderTagColor::Blue,
            modal_handle: ModalHandle::new(false),
            delete_modal_handle: ModalHandle::new(false),
            delete_cancel_focus: cx.focus_handle(),
            delete_confirm_focus: cx.focus_handle(),
            pending_delete_id: None,
            search_query: String::new(),
            list_scroll: ScrollHandle::new(),
            inspector_scroll: ScrollHandle::new(),
            settings_scroll: ScrollHandle::new(),
            toast: None,
            appearance: match launch_mode {
                Some(AppearanceMode::Light) => AppearanceChoice::Light,
                Some(AppearanceMode::Dark) => AppearanceChoice::Dark,
                None => AppearanceChoice::System,
            },
            outer_radius: 26.0,
            outer_rim: OuterRimStyle::Specular,
            sidebar_style: SidebarStyle::Floating,
            glass_frost,
            _subscriptions: vec![
                sub_activation,
                sub_appearance,
                sub_display,
                sub_search,
                sub_theme,
            ],
        }
    }

    fn show_toast(&mut self, title: impl Into<SharedString>, body: impl Into<SharedString>) {
        self.toast = Some(ToastNotice {
            title: title.into(),
            body: body.into(),
        });
    }

    fn add_task(
        &mut self,
        title: String,
        note: String,
        tag: FinderTagColor,
        cx: &mut Context<Self>,
    ) {
        let trimmed = title.trim();
        let final_title: SharedString = if trimmed.is_empty() {
            format!("未命名任务 #{}", self.next_id).into()
        } else {
            trimmed.to_string().into()
        };
        let final_note: SharedString = if note.trim().is_empty() {
            "在右侧检视面板中可以调整完成进度、置顶或更换标签颜色。".into()
        } else {
            note.trim().to_string().into()
        };

        let id = self.next_id;
        self.next_id += 1;
        self.tasks.insert(
            0,
            TaskItem {
                id,
                title: final_title.clone(),
                note: final_note,
                tag,
                completed: false,
                pinned: false,
                progress: 0.25,
            },
        );
        self.selected_task_id = Some(id);
        self.inspector_scroll.set_offset(point(px(0.0), px(0.0)));
        if self.nav == NavSection::Completed || self.nav == NavSection::Settings {
            self.nav = NavSection::All;
        }
        self.show_toast("已创建新任务", format!("已添加到列表：{}", final_title));
        cx.notify();
    }

    fn quick_add_from_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.quick_add_input.read(cx).value().to_string();
        if title.trim().is_empty() {
            self.show_toast("请输入任务内容", "在输入框中填写标题后再点击添加。");
            cx.notify();
            return;
        }
        let tag = self.tag_filter.unwrap_or(FinderTagColor::Blue);
        self.quick_add_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.add_task(title, String::new(), tag, cx);
    }

    fn create_from_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.modal_title_input.read(cx).value().to_string();
        let note = self.modal_note_input.read(cx).value().to_string();
        let tag = self.modal_tag;
        self.modal_title_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.modal_note_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.add_task(title, note, tag, cx);
    }

    fn toggle_completed(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.completed = !task.completed;
            task.progress = if task.completed { 1.0 } else { 0.5 };
            let title = task.title.clone();
            let done = task.completed;
            if done {
                self.show_toast("已完成任务", format!("「{}」已标记完成。", title));
            } else {
                self.show_toast("已恢复任务", format!("「{}」已重新打开。", title));
            }
            cx.notify();
        }
    }

    fn request_delete(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.tasks.iter().any(|task| task.id == id) {
            self.pending_delete_id = Some(id);
            self.delete_modal_handle.open(window, cx);
            cx.notify();
        }
    }

    fn cancel_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_delete_id = None;
        self.delete_modal_handle.close(window, cx);
        cx.notify();
    }

    fn confirm_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The ID is captured when the dialog opens; switching selection cannot
        // change the confirmed target. This is the only call site that removes a task.
        if self.delete_modal_handle.is_open()
            && let Some(id) = self.pending_delete_id.take()
        {
            self.delete_task(id, cx);
        }
        self.delete_modal_handle.close(window, cx);
        cx.notify();
    }

    fn delete_task(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(pos) = self.tasks.iter().position(|t| t.id == id) {
            let removed = self.tasks.remove(pos);
            if self.selected_task_id == Some(id) {
                self.selected_task_id = self.filtered_tasks().first().map(|t| t.id);
                self.inspector_scroll.set_offset(point(px(0.0), px(0.0)));
            }
            self.show_toast("已删除任务", format!("已移除「{}」。", removed.title));
            cx.notify();
        }
    }

    fn filtered_tasks(&self) -> Vec<&TaskItem> {
        let query = self.search_query.trim().to_lowercase();
        let mut items: Vec<&TaskItem> = self
            .tasks
            .iter()
            .filter(|t| match self.nav {
                NavSection::All | NavSection::Settings => true,
                NavSection::Active => !t.completed,
                NavSection::Completed => t.completed,
            })
            .filter(|t| self.tag_filter.is_none_or(|f| t.tag == f))
            .filter(|t| {
                query.is_empty()
                    || t.title.to_lowercase().contains(&query)
                    || t.note.to_lowercase().contains(&query)
            })
            .collect();

        items.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| a.completed.cmp(&b.completed))
                .then_with(|| b.id.cmp(&a.id))
        });
        items
    }

    fn set_appearance_choice(
        &mut self,
        choice: AppearanceChoice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.appearance = choice;
        let sys_mode = AppearanceMode::from_gpui(window.appearance());
        cx.update_global::<ThemeState, _>(|theme, cx| match choice {
            AppearanceChoice::System => theme.set_appearance(sys_mode, true, cx),
            AppearanceChoice::Light => theme.set_appearance(AppearanceMode::Light, false, cx),
            AppearanceChoice::Dark => theme.set_appearance(AppearanceMode::Dark, false, cx),
        });
        Self::sync_window_frame(window, cx);
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    fn render_sidebar_row(
        &self,
        id: impl Into<SharedString>,
        icon: AnyElement,
        label: &'static str,
        badge: Option<usize>,
        selected: bool,
        tokens: &ThemeTokens,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let e = cx.entity().clone();
        let corner = tokens.corner(px(10.0));
        let bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            gpui::transparent_black()
        };
        let hover_bg = if selected {
            tokens.control.sidebar_selection_bg
        } else {
            tokens.control.fill_ghost_hover
        };
        let label_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.primary
        };
        let badge_color = if selected {
            tokens.control.sidebar_selection_text
        } else {
            tokens.text.secondary
        };

        let selected_border = if selected && tokens.mode.is_dark() {
            Some((tokens.control.accent_tinted_rim, px(1.0)))
        } else {
            None
        };

        let focus_tokens = tokens.clone();
        gpui_base::Button::new(id.into())
            .selected(selected)
            .accessibility_label(label)
            .relative()
            .w_full()
            .h(px(30.0))
            .px(px(10.0))
            .rounded(px(10.0))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(9.0))
            .hover(|s| s)
            .focus_visible(move |s| ui_kit::focus::apply_focus_ring(s, &focus_tokens))
            .child(interactive_continuous_layer(
                corner,
                bg,
                hover_bg,
                false,
                selected_border,
                None,
            ))
            .on_click(move |_, _, cx| {
                e.update(cx, |this, cx| on_click(this, cx));
            })
            .child(div().relative().flex_shrink_0().child(icon))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(label_color)
                    .child(label),
            )
            .when_some(badge, |row, count| {
                row.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .min_w(px(16.0))
                        .text_right()
                        .text_size(px(11.0))
                        .line_height(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(badge_color)
                        .child(count.to_string()),
                )
            })
    }

    fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();

        let total = self.tasks.len();
        let done = self.tasks.iter().filter(|t| t.completed).count();
        let active = total.saturating_sub(done);
        let ratio = if total == 0 {
            0.0
        } else {
            done as f32 / total as f32
        };

        let insets = PlatformContext::global(cx)
            .titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let native_traffic_lights = insets.placement == WindowControlsPlacement::LeadingNative;
        let show_traffic_lights = insets.render_custom_window_controls;


        let section_header = |title: &'static str| {
            div()
                .px(px(10.0))
                .pt(px(10.0))
                .pb(px(4.0))
                .text_size(px(11.0))
                .line_height(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens.text.secondary)
                .child(title)
        };

        let icon_color = |selected: bool| {
            if selected {
                tokens.control.sidebar_selection_text
            } else {
                tokens.control.accent
            }
        };

        let mut tag_rows = div().flex().flex_col().gap(px(2.0));
        tag_rows = tag_rows.child(self.render_sidebar_row(
            "sb-tag-all",
            div()
                .w(px(15.0))
                .h(px(15.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .relative()
                        .w(px(8.0))
                        .h(px(8.0))
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(px(8.0)),
                            None,
                            Some((tokens.text.secondary, px(1.3))),
                            None,
                        )),
                )
                .into_any_element(),
            "全部标签",
            None,
            self.tag_filter.is_none() && self.nav != NavSection::Settings,
            &tokens,
            |this, cx| {
                this.tag_filter = None;
                if this.nav == NavSection::Settings {
                    this.nav = NavSection::All;
                }
                cx.notify();
            },
            cx,
        ));

        for (idx, (tag, label)) in DEMO_TAGS.iter().enumerate() {
            let tag = *tag;
            let count = self.tasks.iter().filter(|t| t.tag == tag).count();
            let selected = self.tag_filter == Some(tag) && self.nav != NavSection::Settings;
            tag_rows = tag_rows.child(self.render_sidebar_row(
                format!("sb-tag-{}", idx),
                div()
                    .w(px(15.0))
                    .h(px(15.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(TagDot::new(tag))
                    .into_any_element(),
                label,
                Some(count),
                selected,
                &tokens,
                move |this, cx| {
                    this.tag_filter = Some(tag);
                    if this.nav == NavSection::Settings {
                        this.nav = NavSection::All;
                    }
                    cx.notify();
                },
                cx,
            ));
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_r = self.effective_outer_radius(window);
        let outer_spec = tokens.corner(outer_r);
        let sb_pad = grid.snap(px(8.0));
        let top_bar_h = if is_floating {
            px(52.0) - sb_pad
        } else {
            px(52.0)
        };

        let sidebar_inner = div()
            .relative()
            .flex_1()
            .min_w_0()
            .w_full()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            // Top macOS chrome zone (aligns optically on exact same axis as the right 52px toolbar)
            .child(
                div()
                    .h(top_bar_h)
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    // macOS already has native controls. Reserve their safe area instead of
                    // drawing a second set over them (including when fullscreen hides them).
                    .when(native_traffic_lights, |bar| {
                        bar.child(div().w(insets.leading).h_full().flex_shrink_0())
                    })
                    .when(show_traffic_lights, |bar| {
                        bar.child(div().pl(grid.snap(px(6.0))).h_full().child(TrafficLights::new()))
                    })
                    .when(!show_traffic_lights, |bar| {
                        bar.child(
                            div()
                                .pl(px(16.0))
                                .text_size(px(14.0))
                                .line_height(px(18.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(tokens.text.titlebar)
                                .child("Focus Desk"),
                        )
                    })
                    .child(drag_spacer().flex_1()),
            )
            // Navigation sections (single inner wrapper prevents Taffy flex-shrink overlap)
            .child(
                div()
                    .id("demo-sidebar-nav")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .px(px(10.0))
                            .pb(px(10.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(section_header("任务视图"))
                            .child(self.render_sidebar_row(
                                "sb-nav-all",
                                render_vector_icon(
                                    SidebarIcon::Inbox,
                                    icon_color(self.nav == NavSection::All),
                                ),
                                "全部任务",
                                Some(total),
                                self.nav == NavSection::All,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::All;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.render_sidebar_row(
                                "sb-nav-active",
                                render_vector_icon(
                                    SidebarIcon::Clock,
                                    icon_color(self.nav == NavSection::Active),
                                ),
                                "进行中",
                                Some(active),
                                self.nav == NavSection::Active,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Active;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.render_sidebar_row(
                                "sb-nav-done",
                                render_vector_icon(
                                    SidebarIcon::CheckCircle,
                                    icon_color(self.nav == NavSection::Completed),
                                ),
                                "已完成",
                                Some(done),
                                self.nav == NavSection::Completed,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Completed;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(section_header("标签"))
                            .child(tag_rows)
                            .child(section_header("偏好"))
                            .child(self.render_sidebar_row(
                                "sb-nav-settings",
                                render_vector_icon(
                                    SidebarIcon::Sliders,
                                    icon_color(self.nav == NavSection::Settings),
                                ),
                                "外观与窗口",
                                None,
                                self.nav == NavSection::Settings,
                                &tokens,
                                |this, cx| {
                                    this.nav = NavSection::Settings;
                                    cx.notify();
                                },
                                cx,
                            )),
                    ),
            )
            // Completion progress footer card — mathematically concentric with outer window & floating sidebar
            .child({
                let footer_pad = if is_floating {
                    grid.snap(px(8.0))
                } else {
                    grid.snap(px(12.0))
                };
                let total_inset = if is_floating {
                    sb_pad + footer_pad
                } else {
                    footer_pad
                };
                let outer_r_f32: f32 = outer_r.into();
                let total_inset_f32: f32 = total_inset.into();
                let (card_spec, card_dilate, card_r) =
                    if !window.is_maximized() && outer_r_f32 >= total_inset_f32 + 6.0 {
                        (
                            outer_spec.inset(total_inset),
                            total_inset,
                            px(outer_r_f32 - total_inset_f32),
                        )
                    } else {
                        let fallback_r = if is_floating {
                            let sb_r = if !window.is_maximized() && outer_r_f32 > f32::from(sb_pad) + 6.0 {
                                outer_r_f32 - f32::from(sb_pad)
                            } else {
                                14.0
                            };
                            px((sb_r - f32::from(footer_pad)).max(6.0))
                        } else {
                            px((outer_r_f32 - f32::from(footer_pad)).max(8.0))
                        };
                        (tokens.corner(fallback_r), px(0.0), fallback_r)
                    };
                div()
                    .px(footer_pad)
                    .pb(footer_pad)
                    .child(
                        div()
                            .relative()
                            .px(px(12.0))
                            .py(px(10.0))
                            .rounded(card_r)
                            .flex()
                            .flex_col()
                            .gap(px(7.0))
                            .child(concentric_liquid_glass_layer(
                                card_spec,
                                card_dilate,
                                tokens.glass.platter_bg,
                                tokens.glass.platter_top_sheen,
                                tokens.glass.platter_outer_rim,
                                tokens.glass.platter_specular_rim,
                                tokens.glass.platter_specular_fade,
                                hairline,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .line_height(px(14.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("整体进度"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(5.0))
                                            .child(CircularProgress::small(ratio))
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .line_height(px(16.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tokens.text.primary)
                                                    .child(format!("{:.0}%", ratio * 100.0)),
                                            ),
                                    ),
                            )
                            .child(div().relative().child(ProgressBar::new(ratio).height(px(5.0))))
                            .child(
                                div()
                                    .relative()
                                    .text_size(px(11.0))
                                    .line_height(px(14.0))
                                    .text_color(tokens.text.secondary)
                                    .child(format!("已完成 {} / {} 项任务", done, total)),
                            ),
                    )
            });

        match self.sidebar_style {
            SidebarStyle::EdgeToEdge => div()
                .relative()
                .w(px(236.0))
                .h_full()
                .flex_shrink_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .child(g4_corners_fill_layer(
                    outer_spec,
                    sidebar_background(&tokens),
                    true,
                    false,
                    false,
                    true,
                ))
                .child(sidebar_inner)
                .child(
                    div()
                        .relative()
                        .w(hairline)
                        .h_full()
                        .flex_shrink_0()
                        .bg(tokens.border.hairline),
                )
                .into_any_element(),
            SidebarStyle::Floating => {
                // Exact normal-offset G⁴ contour concentric with the outer window (`0.000px` corner
                // gap drift at every angle), floating ABOVE the unified seamless window canvas with
                // full unclipped drop shadow and zero right-edge splice.
                let outer_r_f32: f32 = outer_r.into();
                let sb_pad_f32: f32 = sb_pad.into();
                let (sb_spec, sb_dilate, sb_r) =
                    if !window.is_maximized() && outer_r_f32 > sb_pad_f32 + 6.0 {
                        (
                            outer_spec.inset(sb_pad),
                            sb_pad,
                            px(outer_r_f32 - sb_pad_f32),
                        )
                    } else {
                        let r = px(14.0);
                        (tokens.corner(r), px(0.0), r)
                    };
                let shadow_r = px(f32::from(sb_r) * 1.15);
                div()
                    .relative()
                    .size_full()
                    .rounded(shadow_r)
                    .flex()
                    .flex_col()
                    .shadow(tokens.glass.floating_sidebar_shadow.clone())
                    .child(concentric_liquid_glass_layer(
                        sb_spec,
                        sb_dilate,
                        tokens.glass.floating_sidebar_bg,
                        tokens.glass.platter_top_sheen,
                        tokens.glass.platter_outer_rim,
                        tokens.glass.platter_specular_rim,
                        tokens.glass.platter_specular_fade,
                        hairline,
                    ))
                    .child(sidebar_inner)
                    .into_any_element()
            }
        }
    }

    fn render_workspace_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_dark = tokens.mode.is_dark();

        let visible_count = self.filtered_tasks().len();
        let (title, subtitle) = match self.nav {
            NavSection::All => (
                "全部任务",
                self.tag_filter
                    .map(|t| format!("{} 项 · 标签「{}」", visible_count, tag_label(t)))
                    .unwrap_or_else(|| format!("{} 项任务", visible_count)),
            ),
            NavSection::Active => ("进行中", format!("{} 项待完成", visible_count)),
            NavSection::Completed => ("已完成", format!("{} 项已归档", visible_count)),
            NavSection::Settings => ("外观与窗口", "主题、强调色与纯硬件 G⁴ 轮廓".into()),
        };

        let entity_theme = cx.entity().clone();
        let modal_handle = self.modal_handle.clone();
        let icon_fg = tokens.text.secondary;
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_spec = tokens.corner(self.effective_outer_radius(window));
        let toolbar_bg: Background = if self.nav == NavSection::Settings {
            tokens.surface.l1_content.into()
        } else {
            tokens.surface.l1_card.into()
        };

        div()
            .relative()
            .w_full()
            .h(px(52.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            // In Floating mode, let the unified seamless window canvas flow uninterrupted under
            // the toolbar so there is zero vertical seam at the floating sidebar's right edge.
            .when(!is_floating, |bar| {
                bar.child(g4_corners_fill_layer(
                    outer_spec,
                    toolbar_bg,
                    false,
                    true,
                    false,
                    false,
                ))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    // Title + subtle subtitle (centered cleanly on CJK optical axis, truncates at 860px)
                    .child(
                        drag_spacer()
                            .min_w_0()
                            .overflow_hidden()
                            .pl(px(20.0))
                            .pr(px(12.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(16.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .pt(px(1.0))
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(tokens.text.secondary)
                                    .child(subtitle),
                            ),
                    )
                    // Draggable empty space
                    .child(drag_spacer().flex_1())
                    // Right toolbar controls (unified 25px macOS desktop regular control scale)
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .pr(px(16.0))
                            .when(self.nav != NavSection::Settings, |bar| {
                                bar.child(
                                    div().w(px(180.0)).child(
                                        TextField::new("demo-search", &self.search_input, chosen_height(25))
                                            .search()
                                            .clear_accessibility_label("清除搜索")
                                            .accessibility_label("搜索任务"),
                                    ),
                                )
                            })
                            // Crisp 25×25 circular Liquid Glass icon button matching adjacent 25px controls
                            .child({
                                let focus_tokens = tokens.clone();
                                let tip_text = if is_dark {
                                    "切换至浅色外观"
                                } else {
                                    "切换至深色外观"
                                };
                                let orb_top = Hsla {
                                    a: (tokens.glass.platter_bg.a + 0.14).min(0.96),
                                    ..tokens.glass.platter_bg
                                };
                                div()
                                    .id("toolbar-theme-toggle-wrap")
                                    .tooltip(Tooltip::builder(tip_text))
                                    .child(
                                        gpui_base::Button::new("toolbar-theme-toggle")
                                            .accessibility_label(tip_text)
                                            .relative()
                                            .w(px(25.0))
                                            .h(px(25.0))
                                            .rounded(px(12.5))
                                            .shadow(tokens.glass.platter_shadow.clone())
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|s| s)
                                            .focus_visible(move |s| {
                                                ui_kit::focus::apply_focus_ring(s, &focus_tokens)
                                            })
                                            .child(interactive_glass_layer(
                                                ContinuousCornerSpec::circle(px(25.0)),
                                                orb_top,
                                                tokens.glass.platter_bg,
                                                tokens.glass.platter_hover_bg,
                                                tokens.glass.platter_hover_bg,
                                                tokens.glass.platter_bottom_shade,
                                                tokens.glass.platter_outer_rim,
                                                tokens.glass.platter_specular_rim,
                                                tokens.glass.platter_specular_fade,
                                                hairline,
                                                false,
                                            ))
                                            .on_click(move |_, window, cx| {
                                                let next = if is_dark {
                                                    AppearanceChoice::Light
                                                } else {
                                                    AppearanceChoice::Dark
                                                };
                                                entity_theme.update(cx, |this, cx| {
                                                    this.set_appearance_choice(next, window, cx);
                                                });
                                            })
                                            .child(
                                                div()
                                                    .relative()
                                                    .child(render_theme_icon(is_dark, icon_fg)),
                                            ),
                                    )
                            })
                            .when(self.nav != NavSection::Settings, |bar| {
                                bar.child(
                                    div()
                                        .id("toolbar-new-task-wrap")
                                        .tooltip(Tooltip::builder("创建新任务"))
                                        .child(
                                            Button::new(
                                                "toolbar-new-task",
                                                "+ 新建",
                                                chosen_height(25),
                                            )
                                            .primary()
                                            .on_click(move |_, window, cx| {
                                                modal_handle.open(window, cx);
                                            }),
                                        ),
                                )
                            }),
                    ),
            )
            // Crisp 1 physical-pixel toolbar bottom hairline — inset cleanly in Floating mode so
            // it never collides into the floating Liquid Glass sidebar's right border.
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
    }

    fn render_tasks_workspace(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let visible = self.filtered_tasks();
        let quick_add_entity = cx.entity().clone();

        // Middle Column: Quick-add + clean spacious task list
        let mut rows = div().flex().flex_col().gap(px(4.0));
        if visible.is_empty() {
            rows = rows.child(
                div()
                    .py(px(64.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tokens.text.secondary)
                            .child("暂无匹配的任务"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(tokens.text.tertiary)
                            .child("在上方快速输入，或点击右上角「+ 新建」创建任务"),
                    ),
            );
        } else {
            for task in visible {
                let id = task.id;
                let selected = self.selected_task_id == Some(id);
                let e_select = cx.entity().clone();
                let e_toggle = cx.entity().clone();
                let corner = tokens.corner(px(10.0));
                let row_bg = if selected {
                    tokens.control.accent_tinted_bg
                } else {
                    gpui::transparent_black()
                };
                let row_hover = if selected {
                    tokens.control.accent_tinted_bg
                } else {
                    tokens.control.fill_ghost_hover
                };
                let row_border = if selected {
                    Some((tokens.control.accent_tinted_rim, hairline))
                } else {
                    None
                };

                rows = rows.child(
                    div()
                        .id(format!("task-row-{}", id))
                        .relative()
                        .w_full()
                        .px(px(12.0))
                        .py(px(11.0))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_start()
                        .gap(px(11.0))
                        .hover(|s| s)
                        .child(interactive_continuous_layer(
                            corner, row_bg, row_hover, false, row_border, None,
                        ))
                        .on_click(move |_, _, cx| {
                            e_select.update(cx, |this, cx| {
                                if this.selected_task_id != Some(id) {
                                    this.selected_task_id = Some(id);
                                    this.inspector_scroll.set_offset(point(px(0.0), px(0.0)));
                                    cx.notify();
                                }
                            });
                        })
                        .child(
                            div()
                                .relative()
                                .h(px(20.0))
                                .flex()
                                .items_center()
                                .child(
                                    Checkbox::new(
                                        format!("task-check-{}", id),
                                        if task.completed {
                                            CheckboxState::Checked
                                        } else {
                                            CheckboxState::Unchecked
                                        },
                                    )
                                    .on_change(move |_, _, _, cx| {
                                        e_toggle.update(cx, |this, cx| this.toggle_completed(id, cx));
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .h(px(20.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(7.0))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .line_height(px(18.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if task.completed {
                                                    tokens.text.secondary
                                                } else {
                                                    tokens.text.primary
                                                })
                                                .child(task_preview(task.title.as_ref())),
                                        )
                                        .when(task.pinned, |row| {
                                            row.child(div().flex_shrink_0().child(Badge::new("置顶", chosen_height(20)).accent()))
                                        })
                                        .when(task.completed, |row| {
                                            row.child(div().flex_shrink_0().child(Badge::new("已完成", chosen_height(20)).success()))
                                        }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .line_clamp(2)
                                        .overflow_hidden()
                                        .text_size(px(12.0))
                                        .line_height(px(17.0))
                                        .text_color(tokens.text.secondary)
                                        .child(task_preview(task.note.as_ref())),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .h(px(20.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .flex_shrink_0()
                                .child(TagDot::new(task.tag))
                                .child(
                                    div()
                                        .w(px(32.0))
                                        .text_right()
                                        .text_size(px(11.0))
                                        .line_height(px(14.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(tokens.text.secondary)
                                        .child(format!("{:.0}%", task.progress * 100.0)),
                                ),
                        ),
                );
            }
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let task_list_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            // Inline Quick-Add Strip
            .child(
                div()
                    .px(px(16.0))
                    .py(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child({
                        let quick_enter_entity = cx.entity().clone();
                        div()
                            .flex_1()
                            .on_key_down(move |event, window, cx| {
                                if event.keystroke.key == "enter"
                                    && !quick_enter_entity.read(cx).quick_add_input.read(cx).is_composing()
                                {
                                    window.prevent_default();
                                    cx.stop_propagation();
                                    quick_enter_entity.update(cx, |this, cx| {
                                        this.quick_add_from_input(window, cx);
                                    });
                                }
                            })
                            .child(
                                TextField::new("quick-add-field", &self.quick_add_input, chosen_height(25))
                                    .capsule(true)
                                    .clearable(true)
                                    .clear_accessibility_label("清除文本")
                                    .accessibility_label("快速添加任务"),
                            )
                    })
                    .child(
                        Button::new("quick-add-btn", "添加", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                quick_add_entity.update(cx, |this, cx| {
                                    this.quick_add_from_input(window, cx);
                                });
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
            // Scrollable list with macOS 27 top soft scroll-edge fade
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("tasks-list-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.list_scroll)
                            .p(px(12.0))
                            .child(rows),
                    )
                    .when(
                        is_floating && f32::from(self.list_scroll.offset().y) < -1.0,
                        |el| el.child(scroll_edge_overlay(&tokens, px(12.0))),
                    )
                    .child(OverlayScrollbar::vertical(&self.list_scroll).id("tasks-list-scrollbar")),
            );

        // Right Column: macOS Inspector Panel
        let selected_task = self
            .selected_task_id
            .and_then(|id| self.tasks.iter().find(|t| t.id == id))
            .cloned();

        let outer_spec = tokens.corner(self.effective_outer_radius(window));
        let inspector_pane = div()
            .relative()
            .w(px(300.0))
            .h_full()
            .flex_shrink_0()
            .child(g4_corners_fill_layer(
                outer_spec,
                tokens.surface.l1_content,
                false,
                false,
                true,
                false,
            ))
            .child(
                div()
                    .relative()
                    .size_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(if let Some(task) = selected_task {
                let id = task.id;
                let e_done = cx.entity().clone();
                let e_pin = cx.entity().clone();
                let e_prog = cx.entity().clone();
                let e_del = cx.entity().clone();

                let dot_d = grid.snap_even(px(20.0));
                let inner_d = grid.snap_even(px(7.0));
                let mut tag_dots = div().flex().flex_row().items_center().gap(px(10.0));
                for (idx, (tag, _)) in DEMO_TAGS.iter().enumerate() {
                    let tag = *tag;
                    let active = task.tag == tag;
                    let e_tag = cx.entity().clone();
                    let color = tag.color();
                    tag_dots = tag_dots.child(
                        div()
                            .id(format!("insp-dot-{}", idx))
                            .relative()
                            .w(dot_d)
                            .h(dot_d)
                            .rounded(dot_d * 0.5)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(continuous_layer(
                                ContinuousCornerSpec::circle(dot_d),
                                Some(color),
                                Some((Hsla::from(rgba(0x00000020)), hairline)),
                                None,
                            ))
                            .on_click(move |_, _, cx| {
                                e_tag.update(cx, |this, cx| {
                                    if let Some(t) = this.tasks.iter_mut().find(|t| t.id == id) {
                                        t.tag = tag;
                                        cx.notify();
                                    }
                                });
                            })
                            .when(active, |dot| {
                                dot.child(
                                    div()
                                        .relative()
                                        .w(inner_d)
                                        .h(inner_d)
                                        .child(continuous_layer(
                                            ContinuousCornerSpec::circle(inner_d),
                                            Some(gpui::white()),
                                            None,
                                            None,
                                        )),
                                )
                            }),
                    );
                }

                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    // Inspector header and action footer remain fixed while detail content scrolls.
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("任务检视器"),
                            )
                            .child(Badge::new(tag_label(task.tag), chosen_height(20)).accent()),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .child(
                                div()
                                    .id("inspector-detail-scroll")
                                    .size_full()
                                    .pr(px(12.0))
                                    .overflow_y_scroll()
                                    .track_scroll(&self.inspector_scroll)
                                    .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(14.0))
                    // Title + Note: clear Apple HIG Title3 (16px Bold) -> Body (13px / 19px leading) hierarchy.
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .text_size(px(16.0))
                                    .line_height(px(22.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(tokens.text.primary)
                                    .child(task.title.clone()),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .text_size(px(13.0))
                                    .line_height(px(19.0))
                                    .text_color(tokens.text.secondary)
                                    .child(task.note.clone()),
                            ),
                    )
                    // Grouped settings card
                    .child(
                        l1_card(&tokens, grid)
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(tokens.text.primary)
                                            .child("已完成"),
                                    )
                                    .child(
                                        Switch::new(format!("insp-done-sw-{}", id), task.completed)
                                            .compact(true)
                                            .on_change(move |_, _, _, cx| {
                                                e_done.update(cx, |this, cx| {
                                                    this.toggle_completed(id, cx);
                                                });
                                            }),
                                    ),
                            )
                            .child(Separator::horizontal())
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(tokens.text.primary)
                                            .child("置顶任务"),
                                    )
                                    .child(
                                        Switch::new(format!("insp-pin-sw-{}", id), task.pinned)
                                            .compact(true)
                                            .on_change(move |checked, _, _, cx| {
                                                e_pin.update(cx, |this, cx| {
                                                    if let Some(t) =
                                                        this.tasks.iter_mut().find(|t| t.id == id)
                                                    {
                                                        t.pinned = checked;
                                                        cx.notify();
                                                    }
                                                });
                                            }),
                                    ),
                            )
                            .child(Separator::horizontal())
                            .child(
                                Slider::new("insp-progress-slider", task.progress)
                                    .label("执行进度")
                                    .readout(format!("{:.0}%", task.progress * 100.0))
                                    .ticks(5)
                                    .on_change(move |val, _, cx| {
                                        e_prog.update(cx, |this, cx| {
                                            if let Some(t) =
                                                this.tasks.iter_mut().find(|t| t.id == id)
                                            {
                                                t.progress = val;
                                                t.completed = val >= 0.99;
                                                cx.notify();
                                            }
                                        });
                                    }),
                            ),
                    )
                    // Finder tag color card
                    .child(
                        l1_card(&tokens, grid)
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .line_height(px(18.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(tokens.text.primary)
                                            .child("标签颜色"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .line_height(px(16.0))
                                            .text_color(tokens.text.secondary)
                                            .child(tag_label(task.tag)),
                                    ),
                            )
                            .child(tag_dots),
                    )
                                    ),
                            )
                            .child(
                                OverlayScrollbar::vertical(&self.inspector_scroll)
                                    .id("inspector-scrollbar")
                                    .mode(OverlayScrollbarMode::Always),
                            ),
                    )
                    // Keep routine inspection quiet. The red filled action belongs only
                    // in the explicit confirmation sheet, not across the whole panel.
                    .child(
                        div()
                            .pt(px(6.0))
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .child(
                                Button::new("insp-delete", "删除任务…", chosen_height(25))
                                    .destructive_quiet()
                                    .on_click(move |_, window, cx| {
                                        e_del.update(cx, |this, cx| this.request_delete(id, window, cx));
                                    }),
                            ),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.5))
                    .text_color(tokens.text.secondary)
                    .child("选择左侧任务以查看详情")
                    .into_any_element()
            }),
            );

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row()
            .child(task_list_pane)
            .child(div().w(hairline).h_full().bg(tokens.border.hairline))
            .child(inspector_pane)
    }

    fn render_appearance_thumb(
        &self,
        id: &'static str,
        label: &'static str,
        choice: AppearanceChoice,
        tokens: &ThemeTokens,
        grid: PhysicalPixelGrid,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.appearance == choice;
        let e = cx.entity().clone();
        let border_color = if selected {
            tokens.control.accent
        } else {
            tokens.border.control
        };
        let outer_w = grid.snap_even(px(86.0));
        let outer_h = grid.snap_even(px(56.0));
        let pad = grid.snap(px(3.0));
        let outer_spec = tokens.corner(px(11.0));
        // True analytic inward normal-offset G⁴ curve so all 4 edges + 45° corners are strictly equidistant.
        let inner_spec = outer_spec.inset(pad);
        let bar_spec = tokens.capsule_corner(px(4.0));

        let thumb_half_fill = |fill: Hsla, left_side: bool| {
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    // Expand all 4 sides by `pad` so `inner_spec = outer_spec.inset(pad)` lands
                    // its sharp center seam flush on `bounds` while its outer corners trace the
                    // exact `pad` inward normal offset of `outer_spec`.
                    let outer_bounds = Bounds {
                        origin: point(bounds.origin.x - pad, bounds.origin.y - pad),
                        size: size(
                            bounds.size.width + pad * 2.0,
                            bounds.size.height + pad * 2.0,
                        ),
                    };
                    if let Some(path) = inner_spec.build_corners_fill_path(
                        outer_bounds,
                        left_side,
                        !left_side,
                        !left_side,
                        left_side,
                    ) {
                        window.paint_path(path, fill);
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element()
        };

        let mini_bar = |w: f32, h: f32, color: Hsla| {
            div()
                .relative()
                .w(px(w))
                .h(px(h))
                .child(continuous_layer(bar_spec, Some(color), None, None))
        };

        let mini_window = match choice {
            AppearanceChoice::Light => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .w(px(26.0))
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_row()
                        .gap(px(2.5))
                        .child(thumb_half_fill(Hsla::from(rgba(0xE3E4E8FF)), true))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0x28C840FF)))),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0xFFFFFFFF)), false))
                        .child(mini_bar(28.0, 5.0, Hsla::from(rgba(0xD8D8DCFF))))
                        .child(mini_bar(38.0, 4.0, Hsla::from(rgba(0xEBEBF0FF))))
                        .child(mini_bar(22.0, 4.0, tokens.control.accent)),
                ),
            AppearanceChoice::Dark => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .w(px(26.0))
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_row()
                        .gap(px(2.5))
                        .child(thumb_half_fill(Hsla::from(rgba(0x28282CFF)), true))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF))))
                        .child(div().relative().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0x28C840FF)))),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(6.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0x1C1C1EFF)), false))
                        .child(mini_bar(28.0, 5.0, Hsla::from(rgba(0x48484CFF))))
                        .child(mini_bar(38.0, 4.0, Hsla::from(rgba(0x323236FF))))
                        .child(mini_bar(22.0, 4.0, tokens.control.accent)),
                ),
            AppearanceChoice::System => div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0xF6F6F6FF)), true))
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_row()
                                .gap(px(2.5))
                                .child(div().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFF5F57FF))))
                                .child(div().w(px(4.0)).h(px(4.0)).rounded(px(99.0)).bg(Hsla::from(rgba(0xFEBC2EFF)))),
                        )
                        .child(mini_bar(24.0, 4.0, Hsla::from(rgba(0xD2D2D7FF))))
                        .child(mini_bar(18.0, 4.0, tokens.control.accent)),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .p(px(5.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .gap(px(4.0))
                        .child(thumb_half_fill(Hsla::from(rgba(0x1E1E20FF)), false))
                        .child(mini_bar(24.0, 4.0, Hsla::from(rgba(0x48484CFF))))
                        .child(mini_bar(18.0, 4.0, tokens.control.accent)),
                ),
        };

        div()
            .id(id)
            .cursor_pointer()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                e.update(cx, |this, cx| {
                    this.set_appearance_choice(choice, window, cx);
                });
            })
            .child(
                div()
                    .relative()
                    .w(outer_w)
                    .h(outer_h)
                    .p(pad)
                    .child(continuous_layer(
                        outer_spec,
                        None,
                        Some((border_color, if selected { px(2.0) } else { grid.hairline() })),
                        None,
                    ))
                    .child(mini_window),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if selected {
                        tokens.text.primary
                    } else {
                        tokens.text.secondary
                    })
                    .child(label),
            )
    }

    fn render_settings_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let is_dark = tokens.mode.is_dark();

        let radius_val = match self.outer_radius.round() as i32 {
            14 => "14",
            18 => "18",
            22 => "22",
            _ => "26",
        };
        let e_rad = cx.entity().clone();

        let rim_val = match self.outer_rim {
            OuterRimStyle::Specular => "specular",
            OuterRimStyle::Crisp => "crisp",
            OuterRimStyle::Borderless => "none",
        };
        let e_rim = cx.entity().clone();

        let sb_val = match self.sidebar_style {
            SidebarStyle::EdgeToEdge => "edge",
            SidebarStyle::Floating => "floating",
        };
        let e_sb = cx.entity().clone();
        let e_frost = cx.entity().clone();

        let swatch_d = grid.snap_even(px(20.0));
        let dot_d = grid.snap_even(px(7.0));
        let mut accent_dots = div().flex().flex_row().items_center().gap(grid.snap(px(10.0)));
        for (idx, accent) in AccentColor::ALL.iter().enumerate() {
            let accent = *accent;
            let active = tokens.accent_color == accent;
            let color = accent_swatch_color(accent, is_dark);
            let e_acc = cx.entity().clone();
            accent_dots = accent_dots.child(
                div()
                    .id(format!("accent-swatch-{}", idx))
                    .relative()
                    .w(swatch_d)
                    .h(swatch_d)
                    .flex_shrink_0()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(continuous_layer(
                        ContinuousCornerSpec::circle(swatch_d),
                        Some(color),
                        Some((Hsla::from(rgba(0x00000020)), grid.hairline())),
                        None,
                    ))
                    .on_click(move |_, _, cx| {
                        cx.update_global::<ThemeState, _>(|theme, cx| {
                            theme.set_accent_color(accent, cx);
                        });
                        e_acc.update(cx, |_, cx| cx.notify());
                    })
                    .when(active, |dot| {
                        dot.child(
                            div()
                                .relative()
                                .w(dot_d)
                                .h(dot_d)
                                .child(continuous_layer(
                                    ContinuousCornerSpec::circle(dot_d),
                                    Some(gpui::white()),
                                    None,
                                    None,
                                )),
                        )
                    }),
            );
        }

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let outer_spec = tokens.corner(self.effective_outer_radius(window));
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(!is_floating, |el| {
                el.child(g4_corners_fill_layer(
                    outer_spec,
                    tokens.surface.l1_content,
                    false,
                    false,
                    true,
                    false,
                ))
            })
            .child(
                div()
                    .id("settings-scroll")
                    .relative()
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.settings_scroll)
                    .child(
                        div()
                            .w_full()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(620.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(16.0))
                            // Group 1: macOS Appearance + Accent Swatches (FormSection / FormRow)
                            .child(
                                FormSection::new()
                                    .title("外观与主题")
                                    .row(
                                        FormRow::new("外观")
                                            .leading(FormAvatar::service(IconName::Sun))
                                            .subtitle("点击缩略图切换浅色、深色或跟随系统")
                                            .trailing(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .gap(px(12.0))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-light",
                                                        "浅色",
                                                        AppearanceChoice::Light,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    ))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-dark",
                                                        "深色",
                                                        AppearanceChoice::Dark,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    ))
                                                    .child(self.render_appearance_thumb(
                                                        "thumb-system",
                                                        "自动",
                                                        AppearanceChoice::System,
                                                        &tokens,
                                                        grid,
                                                        cx,
                                                    )),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("强调色")
                                            .leading(FormAvatar::service(IconName::Sparkles))
                                            .subtitle(format!("当前：{}", tokens.accent_color.label()))
                                            .trailing(accent_dots),
                                    ),
                            )
                            // Group 2: Pure Hardware G⁴ Window Contour & Liquid Glass (FormSection / FormRow)
                            .child({
                                let e_clarity = cx.entity().clone();
                                let clarity_val = if self.glass_frost <= 0.25 {
                                    "clear"
                                } else if self.glass_frost >= 0.70 {
                                    "tinted"
                                } else {
                                    "balanced"
                                };
                                let e_ic = cx.entity().clone();
                                let increased = tokens.increased_contrast;

                                FormSection::new()
                                    .title("纯硬件 G⁴ 轮廓与液态玻璃")
                                    .row(
                                        FormRow::new("最外圈圆角半径")
                                            .leading(FormAvatar::service(IconName::SidebarLeft))
                                            .subtitle("实时调整窗口纯硬件 G⁴（1.8243R）连续圆角，侧边栏自动法向等距内偏")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-outer-radius",
                                                    [
                                                        SegmentItem::new("14", "14px"),
                                                        SegmentItem::new("18", "18px"),
                                                        SegmentItem::new("22", "22px"),
                                                        SegmentItem::new("26", "26px"),
                                                    ],
                                                    radius_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let r = match val.as_ref() {
                                                        "14" => 14.0,
                                                        "18" => 18.0,
                                                        "22" => 22.0,
                                                        _ => 26.0,
                                                    };
                                                    e_rad.update(cx, |this, cx| {
                                                        this.outer_radius = r;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("最外圈轮廓描边")
                                            .subtitle("自定义最外圈 1px 物理发丝线与细微内高光")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-outer-rim",
                                                    [
                                                        SegmentItem::new("specular", "精致高光"),
                                                        SegmentItem::new("crisp", "清晰轮廓"),
                                                        SegmentItem::new("none", "极简无框"),
                                                    ],
                                                    rim_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let style = match val.as_ref() {
                                                        "crisp" => OuterRimStyle::Crisp,
                                                        "none" => OuterRimStyle::Borderless,
                                                        _ => OuterRimStyle::Specular,
                                                    };
                                                    e_rim.update(cx, |this, cx| {
                                                        this.outer_rim = style;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("侧边栏样式")
                                            .subtitle("悬浮玻璃展示 macOS 27 同心液态玻璃层次，亦可切换为通栏磨砂")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-sidebar-style",
                                                    [
                                                        SegmentItem::new("floating", "悬浮玻璃"),
                                                        SegmentItem::new("edge", "通栏磨砂"),
                                                    ],
                                                    sb_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let style = if val.as_ref() == "floating" {
                                                        SidebarStyle::Floating
                                                    } else {
                                                        SidebarStyle::EdgeToEdge
                                                    };
                                                    e_sb.update(cx, |this, cx| {
                                                        this.sidebar_style = style;
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("液态玻璃通透预设")
                                            .subtitle("一键切换 Clear（清透）/ Balanced（均衡）/ Tinted（高磨砂）光学层次")
                                            .trailing(
                                                SegmentedControl::new(
                                                    "settings-glass-clarity",
                                                    [
                                                        SegmentItem::new("clear", "清透"),
                                                        SegmentItem::new("balanced", "均衡"),
                                                        SegmentItem::new("tinted", "磨砂"),
                                                    ],
                                                    clarity_val,
                                                    chosen_height(25),
                                                )
                                                .on_change(move |val, _, cx| {
                                                    let clarity = match val.as_ref() {
                                                        "clear" => GlassClarity::Clear,
                                                        "tinted" => GlassClarity::Tinted,
                                                        _ => GlassClarity::Balanced,
                                                    };
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_glass_clarity(clarity, cx);
                                                    });
                                                    e_clarity.update(cx, |this, cx| {
                                                        this.glass_frost = clarity.frost();
                                                        cx.notify();
                                                    });
                                                }),
                                            )
                                            .body(
                                                Slider::new("settings-glass-frost", self.glass_frost)
                                                    .label("液态玻璃磨砂度（Glass Frost）")
                                                    .readout(format!(
                                                        "{:.0}%",
                                                        self.glass_frost * 100.0
                                                    ))
                                                    .on_change(move |val, _, cx| {
                                                        cx.update_global::<ThemeState, _>(
                                                            |theme, cx| {
                                                                theme.set_glass_frost(val, cx);
                                                            },
                                                        );
                                                        e_frost.update(cx, |this, cx| {
                                                            this.glass_frost = val;
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    )
                                    .row(
                                        FormRow::new("增强对比度（Apple 27 辅助功能）")
                                            .leading(FormAvatar::service(IconName::Eye))
                                            .subtitle("强化描边与次级文字对比，并显示开关 I / ○ 辅助标记")
                                            .trailing(
                                                Switch::new(
                                                    "settings-increased-contrast",
                                                    increased,
                                                )
                                                .on_change(move |checked, _, _, cx| {
                                                    cx.update_global::<ThemeState, _>(
                                                        |theme, cx| {
                                                            theme.set_increased_contrast(
                                                                checked, cx,
                                                            );
                                                        },
                                                    );
                                                    e_ic.update(cx, |_, cx| cx.notify());
                                                }),
                                            ),
                                    )
                            }),
                            ),
                    ),
            )
            .child(OverlayScrollbar::vertical(&self.settings_scroll).id("settings-scrollbar"))
    }

    fn render_delete_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let target = self.pending_delete_id.and_then(|id| self.tasks.iter().find(|task| task.id == id));
        let title: SharedString = target.map(|task| task.title.clone()).unwrap_or_else(|| "所选任务".into());
        let cancel = cx.entity().clone();
        let confirm = cx.entity().clone();
        let cancel_focus = self.delete_cancel_focus.clone();
        let confirm_focus = self.delete_confirm_focus.clone();
        let enter_cancel_focus = self.delete_cancel_focus.clone();
        let enter_confirm_focus = self.delete_confirm_focus.clone();
        let enter_cancel = cx.entity().clone();
        let enter_confirm = cx.entity().clone();
        let key_cancel = cx.entity().clone();
        let key_confirm = cx.entity().clone();
        let has_target = target.is_some();

        Modal::new("demo-delete-modal", self.delete_modal_handle.clone(), "删除此任务？")
            .width(px(390.0))
            .opaque_surface(true)
            .icon_symbol(IconName::Warning)
            .icon_style(AppIconStyle::Tinted)
            .backdrop_radius(self.effective_outer_radius(window))
            .initial_focus(self.delete_cancel_focus.clone())
            .description("此操作会永久移除任务，无法撤销。")
            .body(
                div()
                    .id("delete-confirm-title")
                    .w_full()
                    .max_h(px(120.0))
                    .overflow_y_scroll()
                    .px(px(6.0))
                    .py(px(8.0))
                    .child(
                        div().w_full().min_w_0().whitespace_normal()
                            .text_size(tokens.typography.body)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens.text.primary)
                            .child(title),
                    ),
            )
            // Some GPUI backends route Enter to the dialog rather than to its
            // focused button. Check the actual focus handle before acting;
            // an unclaimed Enter elsewhere must not dismiss or delete.
            .on_confirm(move |window, cx| {
                if enter_cancel_focus.is_focused(window) {
                    enter_cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                } else if enter_confirm_focus.is_focused(window) && has_target {
                    enter_confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                }
                false
            })
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "tab" {
                            if has_target && cancel_focus.is_focused(window) {
                                window.focus(&confirm_focus, cx);
                            } else {
                                window.focus(&cancel_focus, cx);
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        } else if event.keystroke.key == "enter" {
                            if cancel_focus.is_focused(window) {
                                key_cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                            } else if confirm_focus.is_focused(window) && has_target {
                                key_confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        Button::new("delete-cancel", "取消", chosen_height(25))
                            .secondary()
                            .track_focus(&self.delete_cancel_focus)
                            .on_click(move |_, window, cx| {
                                cancel.update(cx, |this, cx| this.cancel_delete(window, cx));
                            }),
                    )
                    .child(
                        Button::new("delete-confirm", "删除任务", chosen_height(25))
                            .destructive()
                            .track_focus(&self.delete_confirm_focus)
                            .disabled(target.is_none())
                            .on_click(move |_, window, cx| {
                                confirm.update(cx, |this, cx| this.confirm_delete(window, cx));
                            }),
                    ),
            )
    }

    fn render_modal(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel_handle = self.modal_handle.clone();
        let confirm_handle = self.modal_handle.clone();
        let confirm_entity = cx.entity().clone();
        let enter_entity = cx.entity().clone();

        let mut tag_picker = div().flex().flex_row().flex_wrap().gap(px(6.0));
        for (idx, (tag, label)) in DEMO_TAGS.iter().enumerate() {
            let tag = *tag;
            let e = cx.entity().clone();
            let btn = Button::new(format!("modal-tag-{}", idx), *label, chosen_height(25))
                .leading_icon(TagDot::new(tag));
            let btn = if self.modal_tag == tag {
                btn.tinted()
            } else {
                btn.secondary()
            };
            tag_picker = tag_picker.child(btn.on_click(move |_, _, cx| {
                e.update(cx, |this, cx| {
                    this.modal_tag = tag;
                    cx.notify();
                });
            }));
        }

        Modal::new("demo-create-modal", self.modal_handle.clone(), "新建任务")
            .backdrop_radius(self.effective_outer_radius(window))
            .initial_focus(self.modal_title_input.read(cx).focus_handle(cx))
            .icon_symbol(IconName::Sparkles)
            .description("输入任务标题与备注，按 Enter 键快速创建，按 Esc 键关闭。")
            .on_confirm(move |window, cx| {
                let view = enter_entity.read(cx);
                if view.modal_title_input.read(cx).is_composing() || view.modal_note_input.read(cx).is_composing() {
                    return false;
                }
                enter_entity.update(cx, |this, cx| this.create_from_modal(window, cx));
                true
            })
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        TextField::new("modal-title-field", &self.modal_title_input, chosen_height(25))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("任务标题"),
                    )
                    .child(
                        TextField::new("modal-note-field", &self.modal_note_input, chosen_height(25))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("任务备注"),
                    )
                    .child(tag_picker),
            )
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Button::new("modal-cancel-btn", "取消", chosen_height(25))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                cancel_handle.close(window, cx);
                            }),
                    )
                    .child(
                        Button::new("modal-create-btn", "创建任务", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                confirm_entity
                                    .update(cx, |this, cx| this.create_from_modal(window, cx));
                                confirm_handle.close(window, cx);
                            }),
                    ),
            )
    }
}

impl Render for DemoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.delete_modal_handle.is_open() && self.pending_delete_id.is_some() {
            self.pending_delete_id = None;
        }
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let fonts = PlatformContext::global(cx).font_stack();
        let is_maximized = window.is_maximized();
        let is_dark = tokens.mode.is_dark();
        let is_active = tokens.activity.is_active();
        let e_toast = cx.entity().clone();

        let body = match self.nav {
            NavSection::Settings => self.render_settings_page(window, cx).into_any_element(),
            NavSection::All | NavSection::Active | NavSection::Completed => {
                self.render_tasks_workspace(window, cx).into_any_element()
            }
        };

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let sb_pad = grid.snap(px(8.0));
        let sb_w = grid.snap(px(236.0));
        let workspace_col = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(self.render_workspace_toolbar(window, cx))
            .child(body);

        let inner_app = if is_floating {
            // True macOS 27 Tahoe floating glass hierarchy:
            // 1. Unified right workspace starts cleanly past the floating sidebar + breathing gap
            // 2. Floating Liquid Glass sidebar renders ABOVE the seamless canvas so its right-side
            //    drop shadow fades organically with zero vertical clipping or hard seam.
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .size_full()
                        .pl(sb_w + sb_pad * 2.0)
                        .flex()
                        .flex_col()
                        .child(workspace_col),
                )
                .child(
                    div()
                        .absolute()
                        .top(sb_pad)
                        .left(sb_pad)
                        .bottom(sb_pad)
                        .w(sb_w)
                        .child(self.render_sidebar(window, cx)),
                )
        } else {
            div()
                .relative()
                .size_full()
                .flex()
                .flex_row()
                // Full-height macOS edge-to-edge sidebar
                .child(self.render_sidebar(window, cx))
                // Right unified workspace (52px toolbar + content)
                .child(workspace_col)
        }
        // Transient top-right macOS Notification Center ToastBanner
        .when_some(self.toast.as_ref(), |root, notice| {
            root.child(
                div()
                    .absolute()
                    .top(px(62.0))
                    .right(px(14.0))
                    .w(px(330.0))
                    .child(
                        ToastBanner::new(
                            "demo-toast",
                            notice.title.clone(),
                            notice.body.clone(),
                        )
                        .icon_style(if tokens.mode.is_dark() {
                            AppIconStyle::Tinted
                        } else {
                            AppIconStyle::Light
                        })
                        .on_dismiss(move |_, cx| {
                            e_toast.update(cx, |this, cx| {
                                this.toast = None;
                                cx.notify();
                            });
                        }),
                    ),
            )
        })
        .child(self.render_modal(window, cx))
        .child(self.render_delete_modal(window, cx));

        let outer_radius = self.effective_outer_radius(window);
        let corner_spec = tokens.corner(outer_radius);
        // Unified seamless window canvas: clean flat Apple macOS 27 solid surface with zero
        // diagonal or vertical color gradients across tasks, inspector, toolbar, and settings.
        let window_canvas_bg: Background = if !is_floating {
            tokens.surface.l1_card.into()
        } else {
            tokens.surface.l1_content.into()
        };

        let (outer_stroke, inner_specular) = match (self.outer_rim, is_dark, is_active) {
            (OuterRimStyle::Borderless, _, _) => (None, None),
            (OuterRimStyle::Specular, false, true) => {
                (Some((Hsla::from(rgba(0x00000020)), hairline)), None)
            }
            (OuterRimStyle::Specular, false, false) => {
                (Some((Hsla::from(rgba(0x00000016)), hairline)), None)
            }
            (OuterRimStyle::Specular, true, true) => {
                (Some((Hsla::from(rgba(0xFFFFFF1C)), hairline)), None)
            }
            (OuterRimStyle::Specular, true, false) => {
                (Some((Hsla::from(rgba(0xFFFFFF12)), hairline)), None)
            }
            (OuterRimStyle::Crisp, false, _) => {
                (Some((Hsla::from(rgba(0x00000034)), px(1.0))), None)
            }
            (OuterRimStyle::Crisp, true, _) => {
                (Some((Hsla::from(rgba(0xFFFFFF2A)), px(1.0))), None)
            }
        };

        div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .bg(gpui::transparent_black())
            .text_color(tokens.text.primary)
            .font(fonts.ui_font())
            .text_size(tokens.typography.body)
            // Exact Apple pure Hardware G⁴ window body fill (zero square corners, zero outer shadow)
            .child(g4_corners_fill_layer(
                corner_spec,
                window_canvas_bg,
                true,
                true,
                true,
                true,
            ))
            .child(inner_app)
            // Topmost GPU pure Hardware G⁴ single-pixel outer contour
            .when(!is_maximized && !window.is_fullscreen(), |shell| {
                shell.child(continuous_layer(
                    corner_spec,
                    None,
                    outer_stroke,
                    inner_specular,
                ))
            })
            .into_any_element()
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        ui_kit::init_with_fonts(cx, embedded_apple_fonts());

        let platform = PlatformContext::global(cx);
        let compact = std::env::args().any(|arg| arg == "--compare-window");
        let logical_size = if compact { size(px(960.0), px(620.0)) } else { size(px(1080.0), px(690.0)) };
        let bounds = Bounds::centered(None, logical_size, cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(platform.titlebar_options(Some("Focus Desk"))),
            window_min_size: Some(size(px(860.0), px(540.0))),
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        };

        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| DemoApp::new(window, cx))
        })
        .detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod interaction_tests;
