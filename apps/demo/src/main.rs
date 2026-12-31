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
    Focusable, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Window, WindowBounds, WindowOptions, canvas, div, point, prelude::FluentBuilder, px, rgba, size,
};
use gpui_base::input::InputState;
use ui_kit::surface::{
    concentric_liquid_glass_layer, continuous_layer, g4_corners_fill_layer,
    interactive_continuous_layer, interactive_glass_layer, l1_card, scroll_edge_overlay,
    sidebar_background,
};
use ui_kit::{
    AppIconStyle, Badge, Button, Checkbox, CheckboxState, CircularProgress, FinderTagColor,
    FormAvatar, FormRow, FormSection, Icon, IconName, IconWeight, Modal, ModalHandle,
    OverlayScrollbar, OverlayScrollbarMode, ProgressBar, SegmentItem, SegmentedControl, Separator,
    SidebarStyle, Slider, Switch, TagDot, TextField, ToastBanner, Tooltip, TrafficLights,
    drag_spacer, effective_window_outer_radius, outer_window_border_stroke,
    sync_window_custom_frame,
};
use ui_platform::{PlatformContext, WindowControlsPlacement};
use ui_theme::{
    AccentColor, ActiveThemeExt, AppearanceMode, ContinuousCornerSpec, ControlHeight, GlassClarity,
    PhysicalPixelGrid, ThemeState, ThemeTokens,
};

fn chosen_height(px:u32)->ControlHeight { ControlHeight::new(px).expect("application-supplied height") }

include!(concat!(env!("OUT_DIR"), "/embedded_fonts.rs"));

mod modals;
mod settings;
mod sidebar;
mod tasks;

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
    fn effective_outer_radius(&self, window: &Window, cx: &App) -> Pixels {
        effective_window_outer_radius(window, px(self.outer_radius), cx)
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
        sync_window_custom_frame(window, cx);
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
            sync_window_custom_frame(window, cx);
            cx.notify();
        });

        let sub_appearance = cx.observe_window_appearance(window, |_this, window, cx| {
            let appearance = window.appearance();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.sync_system_appearance(appearance, cx);
            });
            sync_window_custom_frame(window, cx);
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
                note: final_note.clone(),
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
        if self.tag_filter.is_some_and(|f| f != tag) {
            self.tag_filter = None;
        }
        if !self.search_query.is_empty() {
            let q = self.search_query.to_lowercase();
            if !final_title.to_lowercase().contains(&q) && !final_note.to_lowercase().contains(&q) {
                self.search_query.clear();
            }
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
        sync_window_custom_frame(window, cx);
        cx.notify();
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
        let is_dark = tokens.mode.is_dark();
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

        let outer_radius = self.effective_outer_radius(window, cx);
        let corner_spec = tokens.corner(outer_radius);
        // Unified seamless window canvas: clean flat Apple macOS 27 solid surface with zero
        // diagonal or vertical color gradients across tasks, inspector, toolbar, and settings.
        let window_canvas_bg: Background = if !is_floating {
            tokens.surface.l1_card.into()
        } else {
            tokens.surface.l1_content.into()
        };

        let outer_stroke = match self.outer_rim {
            OuterRimStyle::Borderless => None,
            OuterRimStyle::Specular => Some(outer_window_border_stroke(&tokens, hairline)),
            OuterRimStyle::Crisp if !is_dark => Some((Hsla::from(rgba(0x00000034)), hairline)),
            OuterRimStyle::Crisp => Some((Hsla::from(rgba(0xFFFFFF2A)), hairline)),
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
            .when(f32::from(outer_radius) > 0.0, |shell| {
                shell.child(continuous_layer(corner_spec, None, outer_stroke, None))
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
            window_background: platform.preferred_window_background(),
            window_decorations: platform
                .supports_client_rounded_frame()
                .then_some(gpui::WindowDecorations::Client),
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
