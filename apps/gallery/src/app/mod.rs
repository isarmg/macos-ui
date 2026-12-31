//! Gallery application root view: wires `app-core`, `ui-platform`, `ui-theme`, and `ui-kit`.

use std::collections::BTreeSet;

use app_core::{AppCommand, AppState, AppearancePreference, SidebarSection};
use gpui::{
    App, AppContext, BorrowAppContext, Context, Entity, FocusHandle, Focusable, FontWeight, Hsla,
    InteractiveElement, IntoElement, KeyBinding, KeyBindingContextPredicate,
    ParentElement, Pixels, Render, ScrollHandle, SharedString, StatefulInteractiveElement,
    Styled, Subscription, Window, div, prelude::FluentBuilder, px, rgba,
};
use gpui_base::input::{InputState, TextareaState};
use ui_kit::surface::{
    concentric_liquid_glass_layer, continuous_layer, curvature_comb_preview,
    g4_corners_fill_layer, l1_card, l2_elevated_panel, sidebar_background,
};
use ui_kit::{
    Accordion, AccordionItem, AppIcon, AppIconStyle, ArrowButton, ArrowDirection, Badge, Banner,
    Breadcrumb, BreadcrumbItem, Button, ButtonVariant, CalendarDate, CalendarDateRange,
    CapacityBar, Checkbox, CheckboxState, CircularProgress, CircularSlider, CodeBlock, ColorWell,
    ComboBox, CommandItem, CommandPalette, ContextMenu, ControlSize, DatePicker, DateRangePicker,
    Disclosure, DisclosureButton, DisclosureTriangle, EmptyState, FinderTagColor, FormAvatar,
    FormRow, FormSection, GroupBox, Icon, IconName, IconWeight, ImageWell, ListItem, MarkdownView,
    MenuEntry, MenuItem, MenuList, Modal, ModalHandle, MultiSelect, MultiSelectOption,
    MultiSplitPane, NotificationStack, NumberField, OverlayScrollbar, Pagination, PathBar,
    PopUpButton, PopUpOption, Popover, PopoverAnchor, ProgressBar, PullDownButton, Radio,
    RatingControl, SaveDialog, SecureField, SegmentItem, SegmentedControl, Separator,
    SidebarGroup, SidebarItem, SidebarStyle, SidebarTreeNode, Skeleton, Slider, Spinner,
    SplitButton, SplitPane, Stepper, StorageBar, StorageSegment, SvgIcon, Switch, TabBar,
    TabBarItem, TableColumn, TableView, TagDot, TextArea, TextField, TimeOfDay, TimePicker,
    ToastAction, ToastBanner, TokenField, ToolbarGroup, Tooltip, TrafficLights, TreeNode, TreeView,
    UtilityPanel, VirtualList, drag_spacer, effective_window_outer_radius,
    outer_window_border_stroke, reorder_slice, sync_window_custom_frame,
};
use ui_platform::{
    AppMenuModel, LogicalModifier, LogicalShortcut, MenuCommand, MenuHostMode, MenuNode,
    PlatformContext,
};
use ui_theme::{
    AccentColor, ActiveThemeExt, AppearanceMode, ContinuousCornerSpec, ControlHeight, CornerCurve,
    GlassClarity, PhysicalPixelGrid, ThemeState, UiLocale,
};

mod chrome;
mod collections;
mod controls;
mod dpi;
mod file_table;
mod inputs;
mod overlays;
mod overview;
use file_table::FileTable;

fn chosen_height(px: u32) -> ControlHeight {
    ControlHeight::new(px).expect("application-supplied height")
}

fn section_icon_name(section: SidebarSection) -> IconName {
    match section {
        SidebarSection::Overview => IconName::Sparkles,
        SidebarSection::Controls => IconName::Sliders,
        SidebarSection::InputsAndIme => IconName::Document,
        SidebarSection::ListsAndScroll => IconName::Inbox,
        SidebarSection::Overlays => IconName::Bell,
        SidebarSection::DpiAndHairline => IconName::Gear,
    }
}

const PRIMARY_DEMO: LogicalShortcut = LogicalShortcut::primary("s");

pub struct GalleryApp {
    state: AppState,
    focus: FocusHandle,
    search_input: Entity<InputState>,
    demo_search_input: Entity<InputState>,
    ime_input: Entity<InputState>,
    error_input: Entity<InputState>,
    secure_input: Entity<InputState>,
    textarea_input: Entity<TextareaState>,
    combo_input: Entity<InputState>,
    token_input: Entity<InputState>,
    multi_search_input: Entity<InputState>,
    number_budget_input: Entity<InputState>,
    command_input: Entity<InputState>,
    command_palette_open: bool,
    modal_input: Entity<InputState>,
    save_filename_input: Entity<InputState>,
    modal_handle: ModalHandle,
    sheet_handle: ModalHandle,
    stacked_alert_handle: ModalHandle,
    save_dialog_handle: ModalHandle,
    save_location: SharedString,
    app_menu_focus: FocusHandle,
    demo_menu_focus: FocusHandle,
    list_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    segmented_demo_value: SharedString,
    density_demo: ControlHeight,
    sidebar_style: SidebarStyle,
    switch_auto_frost: bool,
    switch_haptics: bool,
    checkbox_hairline: CheckboxState,
    checkbox_mixed: CheckboxState,
    radio_tab_mode: usize,
    stepper_radius: u32,
    popup_scale: SharedString,
    disclosure_open: bool,
    disclosure_btn_open: bool,
    inline_triangle_open: bool,
    form_row_expanded: bool,
    image_well_populated: bool,
    tree_workspace_open: bool,
    tree_crates_open: bool,
    centered_slider_val: f32,
    vertical_slider_val: f32,
    dial_value: f32,
    var_icon_value: f32,
    well_color: Hsla,
    well_hex: SharedString,
    token_chips: Vec<SharedString>,
    tick_density: f32,
    rating_stars: u8,
    doc_tabs: Vec<TabBarItem>,
    active_doc_tab: SharedString,
    next_tab_seq: usize,
    split_pane_width: gpui::Pixels,
    table: FileTable,
    table_selected_names: BTreeSet<&'static str>,
    table_date_col_w: Pixels,
    table_size_col_w: Pixels,
    virtual_selected: Option<usize>,
    tree_nodes: Vec<TreeNode>,
    tree_expanded: BTreeSet<SharedString>,
    tree_selected: BTreeSet<SharedString>,
    size_matrix_checked: [bool; 5],
    size_matrix_radio: usize,
    size_matrix_switch: [bool; 5],
    hud_snap_enabled: bool,
    selected_date: CalendarDate,
    selected_date_range: CalendarDateRange,
    selected_time: TimeOfDay,
    multi_selected: BTreeSet<SharedString>,
    number_budget: f64,
    number_zoom: f64,
    multi_pane_ratios: Vec<f32>,
    dropped_file_name: Option<SharedString>,
    pagination_page: usize,
    accordion_open: BTreeSet<SharedString>,
    show_toast: bool,
    last_action_log: SharedString,
    _subscriptions: Vec<Subscription>,
}

impl GalleryApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut state = AppState::default();
        let launch_mode = AppearanceMode::from_launch_args(std::env::args());
        if let Some(mode) = launch_mode {
            state.dispatch(AppCommand::SetAppearance(match mode {
                AppearanceMode::Light => AppearancePreference::Light,
                AppearanceMode::Dark => AppearancePreference::Dark,
            }));
        }

        // Sync initial appearance, activation, and transparent pure Hardware G⁴ window frame.
        let initial_appearance = window.appearance();
        let initial_active = window.is_window_active();
        cx.update_global::<ThemeState, _>(|theme, cx| {
            if let Some(mode) = launch_mode {
                theme.set_appearance(mode, false, cx);
            } else {
                theme.sync_system_appearance(initial_appearance, cx);
            }
            theme.set_window_active(initial_active, cx);
        });

        sync_window_custom_frame(window, cx);

        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("搜索组件或文档…")
        });
        let demo_search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("独立搜索框示例 (SearchField)…")
        });
        let ime_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("在此测试中文 IME 输入法候选框位置与英中混排…")
                .default_value("Apple HIG 精致桌面控件 · 125%/150% DPI 清晰渲染")
        });
        let error_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入文件名…")
                .default_value("invalid/path:name")
        });
        let secure_input = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("输入系统密钥…")
                .default_value("macos-27-liquid")
        });
        let textarea_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder("多行备注文本域…")
                .default_value("多行文本域支持中文 IME、光标选择与纯硬件 G⁴ 边框。\n点击右下角或回车可继续换行编辑。")
        });
        let combo_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入或选择字体栈…")
                .default_value("SF Pro / PingFang SC")
        });
        let token_input = cx.new(|cx| InputState::new(window, cx).placeholder("输入标签后回车…"));
        let multi_search_input = cx.new(|cx| InputState::new(window, cx).placeholder("筛选选项…"));
        let number_budget_input = cx.new(|cx| {
            InputState::new(window, cx).default_value("$1280")
        });
        let command_input = cx.new(|cx| InputState::new(window, cx));
        let modal_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("输入新条目名称…")
        });
        let save_filename_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入文件名…")
                .default_value("DesignSpec_macOS27.md")
        });

        // Observe OS appearance changes, real window activation (Inactive state), and monitor DPI changes.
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
            // Re-render on monitor/DPI switch so PhysicalPixelGrid recalculates exact 1px hairlines.
            cx.notify();
        });

        let sub_search = cx.observe(&search_input, |this, input, cx| {
            let query = input.read(cx).value().to_string();
            this.state.dispatch(AppCommand::SetSearchQuery(query));
            cx.notify();
        });
        let sub_cmd = cx.observe(&command_input, |_, _, cx| cx.notify());
        let sub_ime = cx.observe(&ime_input, |_, _, cx| cx.notify());
        let sub_theme = cx.observe_global::<ThemeState>(|_this, cx| cx.notify());

        let initial_table = FileTable::default();
        let initial_table_names: BTreeSet<&'static str> =
            BTreeSet::from([initial_table.selected]);
        let initial_tree_nodes = vec![
            TreeNode::branch(
                "workspace",
                "macos-ui",
                [
                    TreeNode::branch(
                        "crates",
                        "crates",
                        [
                            TreeNode::leaf("ui-theme", "ui-theme")
                                .icon(IconName::Sparkles)
                                .badge("tokens"),
                            TreeNode::leaf("ui-kit", "ui-kit")
                                .icon(IconName::Sliders)
                                .badge("60+"),
                            TreeNode::leaf("ui-platform", "ui-platform").icon(IconName::Gear),
                        ],
                    )
                    .icon(IconName::Folder),
                    TreeNode::leaf("cargo", "Cargo.toml").icon(IconName::Document),
                ],
            )
            .icon(IconName::Folder),
        ];

        Self {
            state,
            focus,
            search_input,
            demo_search_input,
            ime_input,
            error_input,
            secure_input,
            textarea_input,
            combo_input,
            token_input,
            multi_search_input,
            number_budget_input,
            command_input,
            command_palette_open: false,
            modal_input,
            save_filename_input,
            modal_handle: ModalHandle::new(false),
            sheet_handle: ModalHandle::new(false),
            stacked_alert_handle: ModalHandle::new(false),
            save_dialog_handle: ModalHandle::new(false),
            save_location: "desktop".into(),
            app_menu_focus: cx.focus_handle(),
            demo_menu_focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            segmented_demo_value: "balanced".into(),
            density_demo: chosen_height(25),
            sidebar_style: SidebarStyle::Floating,
            switch_auto_frost: true,
            switch_haptics: true,
            checkbox_hairline: CheckboxState::Checked,
            checkbox_mixed: CheckboxState::Indeterminate,
            radio_tab_mode: 0,
            stepper_radius: 26,
            popup_scale: "125%".into(),
            disclosure_open: true,
            disclosure_btn_open: false,
            inline_triangle_open: true,
            form_row_expanded: true,
            image_well_populated: true,
            tree_workspace_open: true,
            tree_crates_open: true,
            centered_slider_val: 0.68,
            vertical_slider_val: 0.64,
            dial_value: 0.35,
            var_icon_value: 0.72,
            well_color: Hsla::from(rgba(0x0088FFFF)),
            well_hex: "#0088FF".into(),
            token_chips: vec![
                "macOS 27".into(),
                "Liquid Glass".into(),
                "纯硬件 G⁴ (1.82R)".into(),
            ],
            tick_density: 0.5,
            rating_stars: 4,
            doc_tabs: vec![
                TabBarItem::new("tab-tokens", "palette.rs"),
                TabBarItem::new("tab-corners", "continuous_corner.rs"),
                TabBarItem::new("tab-surface", "surface.rs"),
            ],
            active_doc_tab: "tab-tokens".into(),
            next_tab_seq: 4,
            split_pane_width: px(280.0),
            table: initial_table,
            table_selected_names: initial_table_names,
            table_date_col_w: px(96.0),
            table_size_col_w: px(72.0),
            virtual_selected: Some(0),
            tree_nodes: initial_tree_nodes,
            tree_expanded: BTreeSet::from([
                SharedString::from("workspace"),
                SharedString::from("crates"),
            ]),
            tree_selected: BTreeSet::from([SharedString::from("ui-kit")]),
            size_matrix_checked: [true; 5],
            size_matrix_radio: 2,
            size_matrix_switch: [true; 5],
            hud_snap_enabled: true,
            selected_date: CalendarDate::new(2026, 12, 30).expect("valid date"),
            selected_date_range: CalendarDateRange::new(
                CalendarDate::new(2026, 12, 24).expect("valid date"),
                CalendarDate::new(2026, 12, 30).expect("valid date"),
            ),
            selected_time: TimeOfDay::new(14, 30, 0),
            multi_selected: BTreeSet::from([
                SharedString::from("rust"),
                SharedString::from("gpui"),
            ]),
            number_budget: 1280.0,
            number_zoom: 125.0,
            multi_pane_ratios: vec![0.28, 0.44, 0.28],
            dropped_file_name: None,
            pagination_page: 2,
            accordion_open: BTreeSet::from([SharedString::from("acc-arch")]),
            show_toast: true,
            last_action_log: "macOS 27 全组件展厅：纯硬件 G⁴ · 同心悬浮玻璃 · Apple 字体".into(),
            _subscriptions: vec![
                sub_activation,
                sub_appearance,
                sub_display,
                sub_search,
                sub_cmd,
                sub_ime,
                sub_theme,
            ],
        }
    }

    pub fn install_menus(cx: &mut App) {
        let menus = Self::build_menu_model();
        menus.bind_shortcuts(cx);
        let platform = PlatformContext::global(cx);
        platform.install_app_menus(&menus, cx);

        let shortcut = platform.format_gpui_keystroke(&PRIMARY_DEMO);
        let controls = KeyBindingContextPredicate::parse("GalleryControls").unwrap();
        let primary = MenuCommand { id: "primary-demo".into() };
        cx.bind_keys([KeyBinding::load(
            &shortcut, Box::new(primary), Some(controls.into()), false, None, cx,
        ).expect("invalid primary button shortcut")]);
    }

    fn activate_primary(&mut self, cx: &mut Context<Self>) {
        self.last_action_log = "触发 Primary 主按钮".into();
        cx.notify();
    }

    fn toggle_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.dispatch(AppCommand::ToggleSidebar);
        if !self.state.preferences.sidebar_visible {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    fn handle_menu_command(
        &mut self,
        command: &MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.modal_handle.is_open()
            || self.sheet_handle.is_open()
            || self.stacked_alert_handle.is_open()
            || self.save_dialog_handle.is_open()
        {
            return;
        }
        if self.command_palette_open && command.id.as_ref() != "command-palette" {
            return;
        }
        match command.id.as_ref() {
            "new-item" => self.modal_handle.open(window, cx),
            "command-palette" => {
                self.command_palette_open = !self.command_palette_open;
                if !self.command_palette_open {
                    self.command_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                }
                cx.notify();
            }
            "primary-demo" => self.activate_primary(cx),
            "toggle-sidebar" => self.toggle_sidebar(window, cx),
            "toggle-inactive" => self.toggle_simulated_inactive(window, cx),
            "prefs" => {
                self.state.preferences.sidebar_visible = true;
                self.last_action_log = "在侧边栏调整外观、字体和窗口设置".into();
                cx.notify();
            }
            _ => cx.propagate(),
        }
    }

    fn build_menu_model() -> AppMenuModel {
        AppMenuModel::new(vec![
            MenuNode::submenu(
                "File",
                vec![
                    MenuNode::action("new-item", "New Document", Some(LogicalShortcut::primary("n"))),
                    MenuNode::action(
                        "command-palette",
                        "Command Palette…",
                        Some(LogicalShortcut::primary("k")),
                    ),
                    MenuNode::Separator,
                    MenuNode::action("prefs", "Preferences…", Some(LogicalShortcut::primary(","))),
                ],
            ),
            MenuNode::submenu(
                "View",
                vec![
                    MenuNode::action(
                        "toggle-sidebar",
                        "Toggle Sidebar",
                        Some(LogicalShortcut::primary("b")),
                    ),
                    MenuNode::action(
                        "toggle-inactive",
                        "Toggle Simulated Inactive",
                        Some(LogicalShortcut::primary_shift("i")),
                    ),
                ],
            ),
        ])
    }


    fn set_appearance(
        &mut self,
        pref: AppearancePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.dispatch(AppCommand::SetAppearance(pref));
        let sys_mode = AppearanceMode::from_gpui(window.appearance());
        cx.update_global::<ThemeState, _>(|theme, cx| match pref {
            AppearancePreference::System => theme.set_appearance(sys_mode, true, cx),
            AppearancePreference::Light => theme.set_appearance(AppearanceMode::Light, false, cx),
            AppearancePreference::Dark => theme.set_appearance(AppearanceMode::Dark, false, cx),
        });
        sync_window_custom_frame(window, cx);
        self.last_action_log = format!("外观切换为 {:?}", pref).into();
        cx.notify();
    }

    fn toggle_simulated_inactive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.dispatch(AppCommand::ToggleSimulatedInactive);
        let sim = self.state.preferences.simulate_inactive;
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_simulated_inactive(sim, cx);
        });
        sync_window_custom_frame(window, cx);
        self.last_action_log = if sim {
            "已锁定模拟失焦态 (Inactive) — 观察标题栏降权、主按钮与选中蓝退化为中性灰".into()
        } else {
            "已恢复跟随真实窗口激活态 (Active/Inactive)".into()
        };
        cx.notify();
    }
}

impl Render for GalleryApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let fonts = PlatformContext::global(cx).font_stack();
        let outer_radius = effective_window_outer_radius(window, px(26.0), cx);
        let corner_spec = tokens.corner(outer_radius);

        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let sidebar_visible = self.state.preferences.sidebar_visible;
        let sb_pad = grid.snap(px(8.0));
        let sb_w = grid.snap(px(236.0));

        let workspace_col = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(self.render_workspace_toolbar(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .child(self.render_main_content(window, cx)),
            );

        let inner_app = if !sidebar_visible {
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .child(workspace_col)
        } else if is_floating {
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .size_full()
                        .min_w_0()
                        .pl(sb_w + sb_pad * 2.0)
                        .overflow_hidden()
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
                .child(self.render_sidebar(window, cx))
                .child(workspace_col)
        }
        .child(self.render_modal(outer_radius, cx))
        .child(self.render_sheet_modal(outer_radius, cx))
        .child(self.render_stacked_alert(outer_radius, cx))
        .child(self.render_save_dialog(outer_radius, cx))
        .child(self.render_command_palette(cx));
        let outer_stroke = Some(outer_window_border_stroke(&tokens, hairline));

        div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .when(
                self.state.active_section == SidebarSection::Controls,
                |root| root.key_context("GalleryControls"),
            )
            .on_action(cx.listener(Self::handle_menu_command))
            .bg(gpui::transparent_black())
            .text_color(tokens.text.primary)
            .font(fonts.ui_font())
            .text_size(tokens.typography.body)
            // Exact Apple pure Hardware G⁴ window canvas (zero DWM shadow, zero gradients)
            .child(g4_corners_fill_layer(
                corner_spec,
                tokens.surface.l1_content,
                true,
                true,
                true,
                true,
            ))
            .child(inner_app)
            // Topmost GPU pure Hardware G⁴ outer contour & inner specular rim
            .when(f32::from(outer_radius) > 0.0, |shell| {
                shell.child(continuous_layer(corner_spec, None, outer_stroke, None))
            })
    }
}

#[cfg(test)]
mod interaction_tests;
