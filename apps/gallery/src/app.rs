//! Gallery application root view: wires `app-core`, `ui-platform`, `ui-theme`, and `ui-kit`.

use std::collections::BTreeSet;

use app_core::{AppCommand, AppState, AppearancePreference, SidebarSection};
use gpui::{
    AnyElement, App, AppContext, Background, BorrowAppContext, Context, Entity, FocusHandle,
    Focusable, FontWeight, Hsla, InteractiveElement, IntoElement, KeyBinding,
    KeyBindingContextPredicate, MouseButton, ParentElement, Pixels, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, WindowControlArea,
    canvas, div, prelude::FluentBuilder, px, rgba,
};
use gpui_base::input::{InputState, TextareaState};
use ui_kit::surface::{
    concentric_liquid_glass_layer, continuous_layer, curvature_comb_preview, l1_card,
    l2_elevated_panel, sidebar_background,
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
    UtilityPanel, VirtualList, reorder_slice,
};
use ui_platform::{
    AppMenuModel, LogicalModifier, LogicalShortcut, MenuCommand, MenuHostMode, MenuNode,
    PlatformContext,
};
use ui_theme::{
    AccentColor, ActiveThemeExt, AppearanceMode, ContinuousCornerSpec, ControlHeight, CornerCurve,
    GlassClarity, PhysicalPixelGrid, ThemeState, UiLocale,
};

mod file_table;
use file_table::FileTable;

fn chosen_height(px: u32) -> ControlHeight {
    ControlHeight::new(px).expect("application-supplied height")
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
    table_selected_rows: BTreeSet<usize>,
    table_date_col_w: Pixels,
    virtual_selected: Option<usize>,
    tree_expanded: BTreeSet<SharedString>,
    tree_selected: BTreeSet<SharedString>,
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

        Self::sync_custom_frame(window, cx);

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
            Self::sync_custom_frame(window, cx);
            cx.notify();
        });

        let sub_appearance = cx.observe_window_appearance(window, |_this, window, cx| {
            let appearance = window.appearance();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.sync_system_appearance(appearance, cx);
            });
            Self::sync_custom_frame(window, cx);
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

        let initial_table = FileTable::default();
        let initial_table_sel: BTreeSet<usize> = initial_table
            .sorted_rows()
            .iter()
            .position(|r| r.name == initial_table.selected)
            .into_iter()
            .collect();

        Self {
            state,
            focus,
            search_input,
            demo_search_input,
            ime_input,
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
            table_selected_rows: initial_table_sel,
            table_date_col_w: px(96.0),
            virtual_selected: Some(0),
            tree_expanded: BTreeSet::from([
                SharedString::from("workspace"),
                SharedString::from("crates"),
            ]),
            tree_selected: BTreeSet::from([SharedString::from("ui-kit")]),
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
        if self.modal_handle.is_open() {
            return;
        }
        match command.id.as_ref() {
            "new-item" => self.modal_handle.open(window, cx),
            "command-palette" => {
                self.command_palette_open = !self.command_palette_open;
                if self.command_palette_open {
                    let fh = self.command_input.focus_handle(cx);
                    window.focus(&fh, cx);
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

    fn effective_outer_radius(&self, window: &Window) -> Pixels {
        if !window.is_maximized() && !window.is_fullscreen() {
            px(26.0)
        } else {
            px(0.0)
        }
    }

    fn sync_custom_frame(window: &mut Window, cx: &mut App) {
        let is_dark = cx.theme_tokens().mode.is_dark();
        let is_active = cx.theme_tokens().activity.is_active();
        PlatformContext::global(cx).apply_transparent_custom_frame(window, is_dark, is_active);
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_backdrop_translucent(false, cx);
        });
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
        Self::sync_custom_frame(window, cx);
        self.last_action_log = format!("外观切换为 {:?}", pref).into();
        cx.notify();
    }

    fn toggle_simulated_inactive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.dispatch(AppCommand::ToggleSimulatedInactive);
        let sim = self.state.preferences.simulate_inactive;
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_simulated_inactive(sim, cx);
        });
        Self::sync_custom_frame(window, cx);
        self.last_action_log = if sim {
            "已锁定模拟失焦态 (Inactive) — 观察标题栏降权、主按钮与选中蓝退化为中性灰".into()
        } else {
            "已恢复跟随真实窗口激活态 (Active/Inactive)".into()
        };
        cx.notify();
    }

    fn render_workspace_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let platform = PlatformContext::global(cx);
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let sidebar_visible = self.state.preferences.sidebar_visible;
        let insets = platform.titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let show_in_window_menu = platform.menu_host_mode() == MenuHostMode::InWindowTrigger;
        let sim_inactive = self.state.preferences.simulate_inactive;
        let section = self.state.active_section;
        let current_appearance = match self.state.preferences.appearance {
            AppearancePreference::System => "system",
            AppearancePreference::Light => "light",
            AppearancePreference::Dark => "dark",
        };
        let new_item_shortcut = platform.format_display_shortcut(&LogicalShortcut::primary("n"));
        let sidebar_shortcut = platform.format_display_shortcut(&LogicalShortcut::primary("b"));

        let entity = cx.entity().clone();
        let entity_menu = cx.entity().clone();
        let entity_appearance = cx.entity().clone();
        let entity_inactive = cx.entity().clone();
        let outer_spec = tokens.corner(self.effective_outer_radius(window));
        let icon_color = tokens.text.secondary;

        div()
            .relative()
            .w_full()
            .h(px(52.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .when(!is_floating, |bar| {
                bar.child(g4_corners_fill_layer(
                    outer_spec,
                    tokens.surface.l1_content,
                    !sidebar_visible,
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
                    // When the sidebar is hidden, keep macOS Traffic Lights accessible in the top-left.
                    .when(!sidebar_visible, |bar| {
                        bar.when(!insets.render_custom_window_controls, |b| {
                            b.child(div().w(insets.leading).h_full().flex_shrink_0())
                        })
                        .when(insets.render_custom_window_controls, |b| {
                            b.child(div().pl(px(14.0)).h_full().child(TrafficLights::new()))
                        })
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .pl(if sidebar_visible { px(16.0) } else { px(8.0) })
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id("tb-toggle-sb-wrap")
                                    .tooltip(Tooltip::builder(if sidebar_visible {
                                        "隐藏侧边栏"
                                    } else {
                                        "显示侧边栏"
                                    }))
                                    .child(
                                        Button::new("tb-toggle-sidebar", "切换侧边栏", chosen_height(25))
                                            .ghost()
                                            .circular(true)
                                            .leading_icon(
                                                Icon::new(IconName::SidebarLeft)
                                                    .size(px(15.0))
                                                    .color(icon_color),
                                            )
                                            .on_click(move |_, window, cx| {
                                                entity.update(cx, |this, cx| {
                                                    this.toggle_sidebar(window, cx)
                                                });
                                            }),
                                    ),
                            )
                            .when(show_in_window_menu, |bar| {
                                let menu_focus = self.app_menu_focus.clone();
                                bar.child(
                                    Popover::new("app-menu-popover")
                                        .menu_style()
                                        .track_focus(&menu_focus)
                                        .anchor(PopoverAnchor::BottomLeft)
                                        .trigger(
                                            Button::new("app-menu-trigger", "应用菜单", chosen_height(25))
                                                .ghost()
                                                .circular(true)
                                                .leading_icon(
                                                    Icon::new(IconName::Ellipsis)
                                                        .size(px(14.0))
                                                        .color(icon_color),
                                                ),
                                        )
                                        .content(move |_pop_state, _window, cx| {
                                            let pop_entity = cx.entity().clone();
                                            let pop_entity_sb = pop_entity.clone();
                                            let e1 = entity_menu.clone();
                                            let e2 = entity_menu.clone();
                                            let sc_new = new_item_shortcut.clone();
                                            let sc_sb = sidebar_shortcut.clone();
                                            MenuList::new()
                                                .keyboard_navigation("app-menu-selection", &menu_focus)
                                                .min_width(px(210.0))
                                                .item(
                                                    MenuItem::new("menu-new-doc", "新建条目")
                                                        .shortcut(sc_new)
                                                        .on_select(move |window, cx| {
                                                            pop_entity.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e1.update(cx, |this, cx| {
                                                                this.modal_handle.open(window, cx);
                                                            });
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    MenuItem::new("menu-toggle-sb", "切换侧边栏")
                                                        .shortcut(sc_sb)
                                                        .on_select(move |window, cx| {
                                                            pop_entity_sb.update(cx, |s, cx| {
                                                                s.dismiss(window, cx)
                                                            });
                                                            e2.update(cx, |this, cx| {
                                                                this.toggle_sidebar(window, cx)
                                                            });
                                                        }),
                                                )
                                        }),
                                )
                            }),
                    )
                    // Draggable title zone
                    .child(
                        drag_spacer()
                            .min_w_0()
                            .overflow_hidden()
                            .pl(px(10.0))
                            .pr(px(12.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(15.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child(section.title()),
                            ),
                    )
                    .child(drag_spacer().flex_1())
                    // Trailing unified 25px controls
                    .child({
                        let e_cmd = cx.entity().clone();
                        let sc_k = platform.format_display_shortcut(&LogicalShortcut::primary("k"));
                        div()
                            .flex_shrink_0()
                            .pr(px(16.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                Button::new("tb-cmd-palette", "命令面板", chosen_height(25))
                                    .glass()
                                    .leading_icon(
                                        Icon::new(IconName::Search)
                                            .size(px(12.0))
                                            .color(tokens.text.secondary),
                                    )
                                    .shortcut_hint(sc_k)
                                    .on_click(move |_, window, cx| {
                                        e_cmd.update(cx, |this, cx| {
                                            this.command_palette_open = true;
                                            let fh = this.command_input.focus_handle(cx);
                                            window.focus(&fh, cx);
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                SegmentedControl::new(
                                    "tb-appearance-seg",
                                    [
                                        SegmentItem::new("system", "自动"),
                                        SegmentItem::new("light", "浅色"),
                                        SegmentItem::new("dark", "深色"),
                                    ],
                                    current_appearance,
                                    chosen_height(25),
                                )
                                .on_change(move |val, window, cx| {
                                    let pref = match val.as_ref() {
                                        "light" => AppearancePreference::Light,
                                        "dark" => AppearancePreference::Dark,
                                        _ => AppearancePreference::System,
                                    };
                                    entity_appearance.update(cx, |this, cx| {
                                        this.set_appearance(pref, window, cx);
                                    });
                                }),
                            )
                            .child(
                                Button::new(
                                    "tb-sim-inactive",
                                    if sim_inactive { "失焦中" } else { "模拟失焦" },
                                    chosen_height(25),
                                )
                                .variant(if sim_inactive {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                })
                                .on_click(move |_, window, cx| {
                                    entity_inactive.update(cx, |this, cx| {
                                        this.toggle_simulated_inactive(window, cx);
                                    });
                                }),
                            )
                            .child(
                                div()
                                    .relative()
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(tokens.radius.badge)
                                    .font(platform.font_stack().mono_font())
                                    .text_size(tokens.typography.footnote)
                                    .text_color(tokens.text.secondary)
                                    .child(continuous_layer(
                                        tokens.corner(tokens.radius.badge),
                                        Some(tokens.control.track_well),
                                        None,
                                        None,
                                    ))
                                    .child(div().relative().child(format!("{}% DPI", grid.scale_percent()))),
                            )
                    }),
            )
            // Inset 1px physical hairline in Floating mode so it never collides with the sidebar.
            .child(
                div()
                    .w_full()
                    .when(is_floating, |el| el.px(px(16.0)))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            )
    }

    fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_section = self.state.active_section;
        let platform = PlatformContext::global(cx);
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let is_floating = self.sidebar_style == SidebarStyle::Floating;
        let insets = platform.titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let outer_r = self.effective_outer_radius(window);
        let outer_spec = tokens.corner(outer_r);
        let sb_pad = grid.snap(px(8.0));
        let top_bar_h = if is_floating {
            px(52.0) - sb_pad
        } else {
            px(52.0)
        };

        let mut nav_group = SidebarGroup::new("COMPONENT GALLERY");
        for section in SidebarSection::ALL {
            let section = *section;
            let selected = active_section == section;
            let entity = cx.entity().clone();
            let icon_col = if selected {
                tokens.control.sidebar_selection_text
            } else {
                tokens.control.accent
            };
            nav_group = nav_group.child(
                SidebarItem::new(format!("nav-{:?}", section), section.title())
                    .leading_icon(
                        Icon::new(section_icon_name(section))
                            .size(px(14.0))
                            .weight(IconWeight::Regular)
                            .color(icon_col),
                    )
                    .selected(selected)
                    .on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| {
                            window.focus(&this.focus, cx);
                            this.state.dispatch(AppCommand::SelectSection(section));
                            cx.notify();
                        });
                    }),
            );
        }

        let current_clarity = if tokens.reduce_transparency {
            "tinted"
        } else {
            match GlassClarity::from_frost(tokens.glass_frost) {
                GlassClarity::Clear => "clear",
                GlassClarity::Balanced => "balanced",
                GlassClarity::Tinted | GlassClarity::Opaque => "tinted",
            }
        };
        let entity_clarity = cx.entity().clone();
        let entity_frost = cx.entity().clone();
        let entity_reduce_tr = cx.entity().clone();
        let current_frost = tokens.glass_frost;
        let reduce_transparency = tokens.reduce_transparency;

        let entity_sb_style = cx.entity().clone();
        let current_accent = tokens.accent_color;
        let swatch_d = grid.snap_even(px(16.0));
        let dot_d = grid.snap_even(px(6.0));
        let accent_swatches_row = {
            let mut row = div()
                .px(px(6.0))
                .pt(px(6.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0));
            for &acc in AccentColor::ALL {
                let col = ui_theme::accent_swatch(acc, tokens.mode);
                let selected = acc == current_accent;
                let e_acc = cx.entity().clone();
                row = row.child(
                    div()
                        .id(format!("sb-accent-{:?}", acc))
                        .relative()
                        .flex_shrink_0()
                        .w(swatch_d)
                        .h(swatch_d)
                        .rounded(swatch_d * 0.5)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(swatch_d),
                            Some(col),
                            Some((Hsla::from(rgba(0x00000024)), hairline)),
                            None,
                        ))
                        .when(selected, |d| {
                            d.child(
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
                        })
                        .on_click(move |_, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|theme, cx| {
                                    theme.set_accent_color(acc, cx);
                                });
                                this.last_action_log = format!("系统强调色: {}", acc.label()).into();
                                cx.notify();
                            });
                        }),
                );
            }
            // Custom brand accent swatches (demonstrating arbitrary `AccentColor::custom_hex`)
            for (cid, label, hex) in [
                ("teal", "品牌青 (#00C7BE)", 0x00C7BEu32),
                ("indigo", "品牌靛 (#5E5CE6)", 0x5E5CE6u32),
            ] {
                let acc = AccentColor::custom_hex(hex);
                let col = ui_theme::accent_swatch(acc, tokens.mode);
                let selected = acc == current_accent;
                let e_acc = cx.entity().clone();
                row = row.child(
                    div()
                        .id(format!("sb-accent-custom-{}", cid))
                        .relative()
                        .flex_shrink_0()
                        .w(swatch_d)
                        .h(swatch_d)
                        .rounded(swatch_d * 0.5)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(continuous_layer(
                            ContinuousCornerSpec::circle(swatch_d),
                            Some(col),
                            Some((Hsla::from(rgba(0x00000024)), hairline)),
                            None,
                        ))
                        .when(selected, |d| {
                            d.child(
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
                        })
                        .on_click(move |_, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|theme, cx| {
                                    theme.set_custom_accent(hex, cx);
                                });
                                this.last_action_log = format!("自定义品牌色: {}", label).into();
                                cx.notify();
                            });
                        }),
                );
            }
            row
        };

        let tree_group = {
            let e_ws = cx.entity().clone();
            let e_cr = cx.entity().clone();
            let e_sel1 = cx.entity().clone();
            let e_sel2 = cx.entity().clone();
            let ws_open = self.tree_workspace_open;
            let cr_open = self.tree_crates_open;
            let icon_col = tokens.text.secondary;
            SidebarGroup::new("OUTLINE TREE (L0–L2)").child(
                SidebarTreeNode::new(
                    SidebarItem::new("tree-ws", "macos-ui")
                        .level(0)
                        .leading_icon(Icon::new(IconName::Folder).size(px(14.0)).color(icon_col))
                        .expandable(ws_open, move |next, _, cx| {
                            e_ws.update(cx, |this, cx| {
                                this.tree_workspace_open = next;
                                cx.notify();
                            });
                        }),
                    ws_open,
                )
                .child(
                    SidebarTreeNode::new(
                        SidebarItem::new("tree-crates", "crates")
                            .level(1)
                            .leading_icon(Icon::new(IconName::Folder).size(px(14.0)).color(icon_col))
                            .expandable(cr_open, move |next, _, cx| {
                                e_cr.update(cx, |this, cx| {
                                    this.tree_crates_open = next;
                                    cx.notify();
                                });
                            }),
                        cr_open,
                    )
                    .child(
                        SidebarItem::new("tree-uikit", "ui-kit")
                            .level(2)
                            .leading_icon(
                                Icon::new(IconName::Document).size(px(13.0)).color(icon_col),
                            )
                            .badge("38")
                            .on_click(move |_, _, cx| {
                                e_sel1.update(cx, |this, cx| {
                                    this.last_action_log = "Tree L2: crates/ui-kit".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        SidebarItem::new("tree-uitheme", "ui-theme")
                            .level(2)
                            .leading_icon(
                                Icon::new(IconName::Document).size(px(13.0)).color(icon_col),
                            )
                            .badge("G⁴")
                            .on_click(move |_, _, cx| {
                                e_sel2.update(cx, |this, cx| {
                                    this.last_action_log = "Tree L2: crates/ui-theme".into();
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
        };

        let footer_card = {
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
                    let fallback_r = px(10.0);
                    (tokens.corner(fallback_r), px(0.0), fallback_r)
                };
            div()
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .px(footer_pad)
                .pb(footer_pad)
                .child(
                    div()
                        .relative()
                        .w_full()
                        .min_w_0()
                        .overflow_hidden()
                        .px(px(11.0))
                        .py(px(8.0))
                        .rounded(card_r)
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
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
                                .w_full()
                                .min_w_0()
                                .truncate()
                                .text_size(tokens.typography.caption)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(tokens.text.secondary)
                                .child("纯硬件 G⁴ · SF Pro / PingFang SC"),
                        )
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .min_w_0()
                                .truncate()
                                .text_size(tokens.typography.caption1)
                                .text_color(tokens.text.tertiary)
                                .child(format!(
                                    "{:?} · {:?} · {}% DPI",
                                    tokens.mode,
                                    tokens.activity,
                                    grid.scale_percent()
                                )),
                        ),
                )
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
            // Top macOS chrome zone aligned on the exact same optical axis as the right 52px toolbar
            .child(
                div()
                    .h(top_bar_h)
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .when(!insets.render_custom_window_controls, |bar| {
                        bar.child(div().w(insets.leading).h_full().flex_shrink_0())
                    })
                    .when(insets.render_custom_window_controls, |bar| {
                        bar.child(div().pl(grid.snap(px(6.0))).h_full().child(TrafficLights::new()))
                    })
                    .child(drag_spacer().flex_1()),
            )
            // Sidebar Search Field
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .px(px(10.0))
                    .pb(px(8.0))
                    .child(
                        TextField::new("sidebar-search", &self.search_input, chosen_height(25))
                            .search()
                            .clear_accessibility_label("清除搜索")
                            .accessibility_label("搜索文档"),
                    ),
            )
            // Scrollable navigation & glass controls (single inner wrapper prevents Taffy flex-shrink overlap)
            .child(
                div()
                    .id("gallery-sidebar-scroll")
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
                            .gap(px(10.0))
                            .child(nav_group)
                            .child(tree_group)
                            .child(
                                SidebarGroup::new("LIQUID GLASS & ACCENT")
                                    .child(
                                        div().w_full().min_w_0().px(px(2.0)).pt(px(2.0)).child(
                                            SegmentedControl::new(
                                                "sidebar-clarity-seg",
                                                [
                                                    SegmentItem::new("clear", "清透")
                                                        .disabled(reduce_transparency),
                                                    SegmentItem::new("balanced", "均衡")
                                                        .disabled(reduce_transparency),
                                                    SegmentItem::new("tinted", "磨砂")
                                                        .disabled(reduce_transparency),
                                                ],
                                                current_clarity,
                                                chosen_height(20),
                                            )
                                            .on_change(move |val, _, cx| {
                                                let clarity = match val.as_ref() {
                                                    "clear" => GlassClarity::Clear,
                                                    "tinted" => GlassClarity::Tinted,
                                                    _ => GlassClarity::Balanced,
                                                };
                                                entity_clarity.update(cx, |this, cx| {
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_glass_clarity(clarity, cx);
                                                    });
                                                    this.last_action_log = format!(
                                                        "Liquid Glass 通透模式: {}",
                                                        clarity.label()
                                                    )
                                                    .into();
                                                    cx.notify();
                                                });
                                            }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(6.0)).child(
                                            Slider::new("sidebar-frost-slider", current_frost)
                                                .label("玻璃磨砂度 (Frost)")
                                                .readout(format!(
                                                    "{}%",
                                                    (current_frost * 100.0).round() as u32
                                                ))
                                                .disabled(reduce_transparency)
                                                .on_change(move |val, _, cx| {
                                                    entity_frost.update(cx, |this, cx| {
                                                        cx.update_global::<ThemeState, _>(
                                                            |theme, cx| {
                                                                theme.set_glass_frost(val, cx);
                                                            },
                                                        );
                                                        this.last_action_log = format!(
                                                            "Liquid Glass 不透明度调至 {}%",
                                                            (val * 100.0).round() as u32
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(4.0)).child(
                                            Switch::new("sidebar-floating-mode", is_floating)
                                                .compact(true)
                                                .label("同心悬浮侧栏")
                                                .on_change(move |checked, _, _, cx| {
                                                    entity_sb_style.update(cx, |this, cx| {
                                                        this.sidebar_style = if checked {
                                                            SidebarStyle::Floating
                                                        } else {
                                                            SidebarStyle::EdgeToEdge
                                                        };
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                    )
                                    .child(
                                        div().w_full().min_w_0().px(px(6.0)).pt(px(4.0)).child(
                                            Switch::new(
                                                "sidebar-reduce-transparency",
                                                reduce_transparency,
                                            )
                                            .compact(true)
                                            .label("降低透明度")
                                            .on_change(move |checked, _, _, cx| {
                                                entity_reduce_tr.update(cx, |this, cx| {
                                                    cx.update_global::<ThemeState, _>(|theme, cx| {
                                                        theme.set_reduce_transparency(checked, cx);
                                                    });
                                                    this.last_action_log = if checked {
                                                        "已开启「降低透明度」：全部玻璃切换为高对比实色"
                                                    } else {
                                                        "已关闭「降低透明度」：恢复半透明液态玻璃"
                                                    }
                                                    .into();
                                                    cx.notify();
                                                });
                                            }),
                                        ),
                                    )
                                    .child(accent_swatches_row),
                            ),
                    ),
            )
            .child(footer_card);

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

    fn render_main_content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let section = self.state.active_section;

        div()
            .relative()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .child(
                div()
                    .id("gallery-main-scroll")
                    .size_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.content_scroll)
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .gap(px(20.0))
                            // Section header + live status readout
                            .child(
                                div()
                                    .w_full()
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(16.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(5.0))
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.caption2)
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tokens.control.sidebar_selection_text)
                                                    .child("MACOS UI  /  DESIGN LIBRARY"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.large_title)
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(tokens.text.primary)
                                                    .child(section.title()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(tokens.typography.body)
                                                    .text_color(tokens.text.secondary)
                                                    .child(section.subtitle()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .max_w(px(260.0))
                                            .min_w_0()
                                            .flex_shrink_0()
                                            .px(px(12.0))
                                            .py(px(6.0))
                                            .rounded(tokens.radius.control)
                                            .text_size(tokens.typography.caption)
                                            .text_color(tokens.text.secondary)
                                            .child(continuous_layer(
                                                tokens.corner(tokens.radius.control),
                                                Some(tokens.surface.l1_subtle),
                                                Some((tokens.border.subtle, grid.hairline())),
                                                None,
                                            ))
                                            .child(div().relative().child(self.last_action_log.clone())),
                                    ),
                            )
                            .child(div().w_full().flex_shrink_0().child(Separator::horizontal()))
                            // Section body
                            .child(match section {
                                SidebarSection::Overview => {
                                    self.render_overview_section(window, cx).into_any_element()
                                }
                                SidebarSection::Controls => {
                                    self.render_controls_section(window, cx).into_any_element()
                                }
                                SidebarSection::InputsAndIme => {
                                    self.render_inputs_section(window, cx).into_any_element()
                                }
                                SidebarSection::ListsAndScroll => {
                                    self.render_lists_section(window, cx).into_any_element()
                                }
                                SidebarSection::Overlays => {
                                    self.render_overlays_section(window, cx).into_any_element()
                                }
                                SidebarSection::DpiAndHairline => {
                                    self.render_dpi_section(window, cx).into_any_element()
                                }
                            }),
                    ),
            )
            .child(OverlayScrollbar::vertical(&self.content_scroll))
    }

    fn render_overview_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);

        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .gap(px(20.0))
            // 3-tier surface showcase (L0 / L1 / L2)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_stretch()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .gap(px(14.0))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .p(px(16.0))
                            .rounded(tokens.radius.card)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(continuous_layer(
                                tokens.corner(tokens.radius.card),
                                Some(tokens.surface.l0_sidebar_tint),
                                Some((tokens.border.hairline, grid.hairline())),
                                None,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("L0  /  窗口底板"),
                            )
                            .child(
                                div()
                                    .relative()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("纯净平铺底板与同心悬浮液态玻璃，安静地承载工具栏与侧栏。"),
                            ),
                    )
                    .child(
                        l1_card(&tokens, grid)
                            .flex_1()
                            .min_w_0()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("L1  /  内容表面"),
                            )
                            .child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("正文、列表与表单的高对比阅读面。"),
                            ),
                    )
                    .child(
                        div().flex_1().min_w_0().flex().flex_col().child(
                            l2_elevated_panel(
                                &tokens,
                                grid,
                                tokens.radius.popover,
                                div()
                                    .p(px(16.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("L2  /  浮动表面"),
                                    )
                                    .child(
                                        div()
                                            .text_size(tokens.typography.body_sm)
                                            .text_color(tokens.text.secondary)
                                            .child("柔和层级阴影、连续圆角与清晰边界。"),
                                    ),
                            )
                            .flex_1(),
                        ),
                    ),
            )
            // Compact all-in-one preview of core components
            .child(self.render_controls_section(window, cx))
            .child(self.render_inputs_section(window, cx))
            .child(self.render_overlays_section(window, cx))
    }

    fn render_controls_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let entity_btn = cx.entity().clone();
        let entity_seg = cx.entity().clone();
        let entity_density = cx.entity().clone();
        let density_key = match self.density_demo.get() {15=>"15",25=>"25",40=>"40",_=>"50"};
        let active_size = self.density_demo;
        let platform = PlatformContext::global(cx);
        let save_hint = platform.format_display_shortcut(&PRIMARY_DEMO);

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.title2)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("按钮与控件"),
                            )
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("一致的视觉权重、触达范围与交互状态"),
                            ),
                    )
                    .child(
                        SegmentedControl::new(
                            "density-picker",
                            [
                                SegmentItem::new("15", "15px"),
                                SegmentItem::new("25", "25px"),
                                SegmentItem::new("40", "40px"),
                                SegmentItem::new("50", "50px"),
                            ],
                            density_key,
                            chosen_height(20),
                        )
                        .on_change(move |val, _, cx| {
                            entity_density.update(cx, |this, cx| {
                                this.density_demo = match val.as_ref() {
                                    "15" => chosen_height(15),
                                    "40" => chosen_height(40),
                                    "50" => chosen_height(50),
                                    _ => chosen_height(25),
                                };
                                cx.notify();
                            });
                        }),
                    ),
            )
            .child(
                div()
                    .text_size(tokens.typography.caption2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.secondary)
                    .child("01  操作层级 · ACTIONS"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("btn-primary-demo-wrap")
                            .tooltip(Tooltip::builder_with_shortcut("触发主要操作", save_hint))
                            .child(
                                Button::new("btn-primary-demo", "主要操作", active_size)
                                    .primary()
                                    .on_click(move |_, _, cx| {
                                        entity_btn.update(cx, |this, cx| this.activate_primary(cx));
                                    }),
                            ),
                    )
                    .child(
                        Button::new("btn-secondary-demo", "次级操作", active_size)
                            .secondary(),
                    )
                    .child(
                        Button::new("btn-tinted-demo", "强调", active_size)
                            .tinted(),
                    )
                    .child(
                        Button::new("btn-glass-demo", "液态玻璃", active_size)
                            .glass(),
                    )
                    .child(
                        Button::new("btn-ghost-demo", "轻按钮", active_size)
                            .ghost(),
                    )
                    .child(
                        Button::new("btn-destructive-tinted-demo", "移除", active_size)
                            .destructive_tinted(),
                    )
                    .child(
                        Button::new("btn-destructive-demo", "删除…", active_size)
                            .destructive_quiet(),
                    )
                    .child(
                        Button::new("btn-confirm-danger-demo", "确认删除", active_size)
                            .destructive(),
                    )
                    .child(
                        Button::new("btn-disabled-demo", "禁用", active_size)
                            .secondary()
                            .disabled(true),
                    ),
            )
            .child(Separator::horizontal())
            .child(
                div()
                    .text_size(tokens.typography.caption2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens.text.secondary)
                    .child("02  选择与调节 · SELECTION"),
            )
            .child({
                let e_cb1 = cx.entity().clone();
                let e_cb2 = cx.entity().clone();
                let e_r0 = cx.entity().clone();
                let e_r1 = cx.entity().clone();
                let e_st_inc = cx.entity().clone();
                let e_st_dec = cx.entity().clone();
                let step_val = self.stepper_radius;
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(14.0))
                            .child(
                                Checkbox::new("demo-cb-hairline", self.checkbox_hairline)
                                    .label("物理 1px 对齐")
                                    .on_change(move |st, _, _, cx| {
                                        e_cb1.update(cx, |this, cx| {
                                            this.checkbox_hairline = st;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Checkbox::new("demo-cb-mixed", self.checkbox_mixed)
                                    .label("混合态 (Mixed)")
                                    .on_change(move |st, _, _, cx| {
                                        e_cb2.update(cx, |this, cx| {
                                            this.checkbox_mixed = st;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Radio::new("demo-rad-0", self.radio_tab_mode == 0)
                                    .label("标签页")
                                    .on_change(move |_, _, _, cx| {
                                        e_r0.update(cx, |this, cx| {
                                            this.radio_tab_mode = 0;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Radio::new("demo-rad-1", self.radio_tab_mode == 1)
                                    .label("独立窗")
                                    .on_change(move |_, _, _, cx| {
                                        e_r1.update(cx, |this, cx| {
                                            this.radio_tab_mode = 1;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                Stepper::new("demo-stepper", format!("{} pt", step_val), chosen_height(25))
                                    .on_increment(move |_, cx| {
                                        e_st_inc.update(cx, |this, cx| {
                                            this.stepper_radius = (this.stepper_radius + 1).min(48);
                                            cx.notify();
                                        });
                                    })
                                    .on_decrement(move |_, cx| {
                                        e_st_dec.update(cx, |this, cx| {
                                            this.stepper_radius = this.stepper_radius.saturating_sub(1).max(4);
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(div().w(px(88.0)).child(ProgressBar::new(step_val as f32 / 48.0)))
                            .child(TagDot::new(FinderTagColor::Orange))
                            .child(TagDot::new(FinderTagColor::Blue))
                            .child(Badge::new("macOS 27", chosen_height(20))),
                    )
            })
            .child(Separator::horizontal())
            .child({
                let entity_sw1 = cx.entity().clone();
                let entity_sw2 = cx.entity().clone();
                let entity_sl = cx.entity().clone();
                let frost_val = tokens.glass_frost;
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(16.0))
                            .child(
                                Switch::new("demo-sw-frost", self.switch_auto_frost)
                                    .label("标准开关 (Switch)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_sw1.update(cx, |this, cx| {
                                            this.switch_auto_frost = checked;
                                            this.last_action_log =
                                                format!("macOS 27 Switch: {}", if checked { "开" } else { "关" })
                                                    .into();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Switch::new("demo-sw-haptics", self.switch_haptics)
                                    .compact(true)
                                    .label("紧凑开关 (36×18pt)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_sw2.update(cx, |this, cx| {
                                            this.switch_haptics = checked;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child({
                                let e_ic = cx.entity().clone();
                                Switch::new("demo-sw-contrast", tokens.increased_contrast)
                                    .compact(true)
                                    .label("增强对比度 (AX)")
                                    .on_change(move |checked, _, _, cx| {
                                        cx.update_global::<ThemeState, _>(|theme, cx| {
                                            theme.set_increased_contrast(checked, cx);
                                        });
                                        e_ic.update(cx, |this, cx| {
                                            this.last_action_log = format!(
                                                "Apple 27 增强对比度: {}",
                                                if checked { "开" } else { "关" }
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                            }),
                    )
                    .child(
                        div()
                            .w(px(220.0))
                            .child(
                                Slider::new("demo-glass-slider", frost_val)
                                    .disabled(tokens.reduce_transparency)
                                    .label("液态玻璃磨砂度 (Frost)")
                                    .readout(format!("{}%", (frost_val * 100.0).round() as u32))
                                    .on_change(move |v, _, cx| {
                                        entity_sl.update(cx, |this, cx| {
                                            cx.update_global::<ThemeState, _>(|theme, cx| {
                                                theme.set_glass_frost(v, cx);
                                            });
                                            this.last_action_log =
                                                format!("玻璃磨砂度: {}%", (v * 100.0).round() as u32).into();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
            })
            .child(Separator::horizontal())
            .child({
                let e_pop = cx.entity().clone();
                let e_cw = cx.entity().clone();
                let e_disc = cx.entity().clone();
                let e_tick = cx.entity().clone();
                let tick_val = self.tick_density;
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        PopUpButton::new(
                                            "demo-popup-scale",
                                            [
                                                PopUpOption::new("100%", "100% · 标准"),
                                                PopUpOption::new("125%", "125% · 推荐"),
                                                PopUpOption::new("150%", "150% · 精细"),
                                                PopUpOption::new("200%", "200% · Retina"),
                                            ],
                                            self.popup_scale.clone(),
                                            chosen_height(25),
                                        )
                                        .on_change(move |val, _, cx| {
                                            e_pop.update(cx, |this, cx| {
                                                this.popup_scale = val.clone();
                                                this.last_action_log = format!("PopUpButton 选中: {}", val).into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        ColorWell::new("demo-color-well", self.well_color, chosen_height(25))
                                            .hex_label(self.well_hex.clone())
                                            .on_change(move |col, hex, _, cx| {
                                                e_cw.update(cx, |this, cx| {
                                                    this.well_color = col;
                                                    this.well_hex = hex.clone();
                                                    this.last_action_log = format!("ColorWell 选色: {}", hex).into();
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            )
                            .child({
                                let e_rate = cx.entity().clone();
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        RatingControl::new("demo-rating", self.rating_stars)
                                            .on_change(move |stars, _, cx| {
                                                e_rate.update(cx, |this, cx| {
                                                    this.rating_stars = stars;
                                                    this.last_action_log =
                                                        format!("RatingControl 评分: {}/5", stars)
                                                            .into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(CapacityBar::new(7, 10))
                                    .child(CircularProgress::small(0.72))
                                    .child(CircularProgress::new(0.68).label("68%"))
                                    .child(Spinner::small().animated("demo-spinner-sm"))
                                    .child(Spinner::regular().animated("demo-spinner"))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(ProgressBar::new(0.68))
                            .child(ProgressBar::indeterminate("demo-indeterminate-bar")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(6.0))
                            .child(Badge::new("Neutral", chosen_height(20)))
                            .child(Badge::new("Accent", chosen_height(20)).accent())
                            .child(Badge::new("Verified", chosen_height(20)).success())
                            .child(Badge::new("125% DPI", chosen_height(20)).warning())
                            .child(Badge::new("Destructive", chosen_height(20)).destructive()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(10.0))
                            .child({
                                let e_split = cx.entity().clone();
                                let e_split_m = cx.entity().clone();
                                SplitButton::new("demo-split-primary", "导出快照", active_size)
                                    .primary()
                                    .leading_icon(
                                        Icon::new(IconName::ArrowUpRight)
                                            .size(px(13.0))
                                            .color(if tokens.mode.is_dark() {
                                                tokens.control.accent_tinted_text
                                            } else {
                                                tokens.text.on_accent
                                            }),
                                    )
                                    .on_click(move |_, _, cx| {
                                        e_split.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 触发主操作「导出快照」".into();
                                            cx.notify();
                                        });
                                    })
                                    .on_menu_click(move |_, _, cx| {
                                        e_split_m.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 点击右侧下拉选项".into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_sp2 = cx.entity().clone();
                                SplitButton::new("demo-split-secondary", "共享", active_size)
                                    .secondary()
                                    .on_click(move |_, _, cx| {
                                        e_sp2.update(cx, |this, cx| {
                                            this.last_action_log = "SplitButton: 共享".into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_help = cx.entity().clone();
                                div()
                                    .id("demo-help-btn-wrap")
                                    .tooltip(Tooltip::builder("macOS 27 圆形 Help 按钮"))
                                    .child(Button::help("demo-help-btn").on_click(move |_, _, cx| {
                                        e_help.update(cx, |this, cx| {
                                            this.last_action_log = "点击 macOS 27 Help (?) 圆形按钮".into();
                                            cx.notify();
                                        });
                                    }))
                            })
                            .child({
                                let e_tri = cx.entity().clone();
                                DisclosureTriangle::new("demo-inline-tri", self.inline_triangle_open)
                                    .label("内联三角 (DisclosureTriangle)")
                                    .on_toggle(move |open, _, _, cx| {
                                        e_tri.update(cx, |this, cx| {
                                            this.inline_triangle_open = open;
                                            this.last_action_log = format!(
                                                "DisclosureTriangle: {}",
                                                if open { "展开" } else { "折叠" }
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_pd = cx.entity().clone();
                                let e_pd2 = cx.entity().clone();
                                PullDownButton::new("demo-pulldown-btn", "动作菜单", active_size)
                                    .leading_icon(
                                        Icon::new(IconName::Share)
                                            .size(px(13.0))
                                            .color(tokens.text.secondary),
                                    )
                                    .header("快捷操作")
                                    .item(
                                        MenuItem::new("pd-copy", "拷贝设计令牌")
                                            .leading_icon(Icon::new(IconName::Copy).size(px(12.0)))
                                            .on_select(move |_, cx| {
                                                e_pd.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "PullDownButton: 拷贝设计令牌".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .item(
                                        MenuItem::new("pd-dl", "导出资产包")
                                            .leading_icon(Icon::new(IconName::Download).size(px(12.0)))
                                            .on_select(move |_, cx| {
                                                e_pd2.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "PullDownButton: 导出资产包".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            })
                            .child({
                                let e_db = cx.entity().clone();
                                DisclosureButton::new(
                                    "demo-disclosure-btn",
                                    self.disclosure_btn_open,
                                    active_size,
                                )
                                .label("高级")
                                .on_toggle(move |open, _, _, cx| {
                                    e_db.update(cx, |this, cx| {
                                        this.disclosure_btn_open = open;
                                        cx.notify();
                                    });
                                })
                            })
                            .child({
                                let e_l = cx.entity().clone();
                                let e_r = cx.entity().clone();
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        ArrowButton::new("demo-arr-l", ArrowDirection::Left, active_size)
                                            .on_click(move |_, _, cx| {
                                                e_l.update(cx, |this, cx| {
                                                    this.last_action_log = "ArrowButton: 上一项".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        ArrowButton::new("demo-arr-r", ArrowDirection::Right, active_size)
                                            .on_click(move |_, _, cx| {
                                                e_r.update(cx, |this, cx| {
                                                    this.last_action_log = "ArrowButton: 下一项".into();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(16.0))
                            .child({
                                let e_cs = cx.entity().clone();
                                let cval = self.centered_slider_val;
                                let signed = ((cval - 0.5) * 200.0).round() as i32;
                                div().w(px(230.0)).child(
                                    Slider::new("demo-centered-slider", cval)
                                        .centered(true)
                                        .label("双极居中滑块 (Centered Slider)")
                                        .readout(format!("{:+}%", signed))
                                        .on_change(move |v, _, cx| {
                                            e_cs.update(cx, |this, cx| {
                                                this.centered_slider_val = v;
                                                cx.notify();
                                            });
                                        }),
                                )
                            })
                            .child({
                                let e_vs = cx.entity().clone();
                                let vval = self.vertical_slider_val;
                                Slider::new("demo-vertical-slider", vval)
                                    .vertical(px(96.0))
                                    .label("垂直")
                                    .readout(format!("{}%", (vval * 100.0).round() as u32))
                                    .on_change(move |v, _, cx| {
                                        e_vs.update(cx, |this, cx| {
                                            this.vertical_slider_val = v;
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_dial = cx.entity().clone();
                                let dval = self.dial_value;
                                CircularSlider::new("demo-dial-slider", dval)
                                    .diameter(px(42.0))
                                    .ticks(12)
                                    .label("旋钮 Dial")
                                    .readout(format!("{:.0}°", dval * 360.0))
                                    .on_change(move |v, _, cx| {
                                        e_dial.update(cx, |this, cx| {
                                            this.dial_value = v;
                                            cx.notify();
                                        });
                                    })
                            })
                            .child({
                                let e_iw = cx.entity().clone();
                                let e_iw_clr = cx.entity().clone();
                                let populated = self.image_well_populated;
                                let mut well = ImageWell::new("demo-image-well")
                                    .size(px(168.0), px(96.0))
                                    .placeholder("点击加载示例封面")
                                    .on_click(move |_, _, cx| {
                                        e_iw.update(cx, |this, cx| {
                                            this.image_well_populated = !this.image_well_populated;
                                            this.last_action_log = if this.image_well_populated {
                                                "ImageWell: 已载入 OS 27 封面预览"
                                            } else {
                                                "ImageWell: 已切换为空槽位"
                                            }
                                            .into();
                                            cx.notify();
                                        });
                                    })
                                    .on_clear(move |_, cx| {
                                        e_iw_clr.update(cx, |this, cx| {
                                            this.image_well_populated = false;
                                            this.dropped_file_name = None;
                                            this.last_action_log = "ImageWell: 已清除图片".into();
                                            cx.notify();
                                        });
                                    })
                                    .on_file_drop({
                                        let e_drop = cx.entity().clone();
                                        move |paths, _, cx| {
                                            let first = paths
                                                .first()
                                                .and_then(|p| p.file_name())
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| "dropped_file".to_string());
                                            e_drop.update(cx, |this, cx| {
                                                this.image_well_populated = true;
                                                this.dropped_file_name = Some(first.clone().into());
                                                this.last_action_log = format!(
                                                    "ImageWell 系统拖放 {} 个文件: {}",
                                                    paths.len(),
                                                    first
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }
                                    });
                                if populated {
                                    let file_title = self
                                        .dropped_file_name
                                        .clone()
                                        .unwrap_or_else(|| "Tahoe_Hero.heic".into());
                                    well = well.preview(
                                        div()
                                            .size_full()
                                            .bg(tokens.control.accent_tinted_bg)
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(10.0))
                                            .child(
                                                AppIcon::new(IconName::Photo)
                                                    .size(px(36.0))
                                                    .style(if tokens.mode.is_dark() {
                                                        AppIconStyle::Tinted
                                                    } else {
                                                        AppIconStyle::Light
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        div()
                                                            .text_size(tokens.typography.caption)
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(tokens.text.primary)
                                                            .child(file_title),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(tokens.typography.caption1)
                                                            .text_color(tokens.text.secondary)
                                                            .child("3840 × 2160"),
                                                    ),
                                            ),
                                    );
                                }
                                well
                            }),
                    )
                    .child(
                        FormSection::new()
                            .title("FormSection / FormRow · 系统设置分组表单 + 矢量 Icon & OS 27 AppIcon")
                            .footer("OS 27 AppIcon 支持 Light / Dark / Tinted 三套外观；Icon 支持双色分层（Hierarchical）与光学线宽。")
                            .row(
                                FormRow::new("统一 GPU 矢量图标 (Icon)")
                                    .subtitle("基于 4 象限三次贝塞尔真圆与光学线宽缩放")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(10.0))
                                            .children(
                                                [
                                                    IconName::Sparkles,
                                                    IconName::Sun,
                                                    IconName::Moon,
                                                    IconName::Search,
                                                    IconName::Inbox,
                                                    IconName::Clock,
                                                    IconName::CheckCircle,
                                                    IconName::Sliders,
                                                    IconName::Folder,
                                                    IconName::Bell,
                                                    IconName::Gear,
                                                ]
                                                .into_iter()
                                                .map(|name| {
                                                    Icon::new(name)
                                                        .size(px(17.0))
                                                        .weight(IconWeight::Medium)
                                                        .color(tokens.control.accent)
                                                        .hierarchical()
                                                }),
                                            ),
                                    ),
                            )
                            .row({
                                let e_var = cx.entity().clone();
                                let v = self.var_icon_value;
                                FormRow::new("SF Symbols Multicolor & 可变数值 (Variable Value)")
                                    .leading(FormAvatar::service(IconName::Sparkles))
                                    .subtitle("拖动滑块实时驱动 Wi-Fi / 音量 / 信号格 / 电池电量分级渲染")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(Icon::new(IconName::Wifi).size(px(19.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::SpeakerWave).size(px(19.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::SignalBars).size(px(18.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::Battery).size(px(22.0)).multicolor().variable_value(v))
                                            .child(Icon::new(IconName::CheckCircle).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Warning).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Info).size(px(19.0)).multicolor())
                                            .child(Icon::new(IconName::Folder).size(px(20.0)).multicolor()),
                                    )
                                    .body(
                                        Slider::new("demo-var-icon-slider", v)
                                            .label("Variable Value 强度")
                                            .readout(format!("{}%", (v * 100.0).round() as u32))
                                            .on_change(move |next, _, cx| {
                                                e_var.update(cx, |this, cx| {
                                                    this.var_icon_value = next;
                                                    cx.notify();
                                                });
                                            }),
                                    )
                            })
                            .row({
                                let e_fexp = cx.entity().clone();
                                FormRow::new("五档标准尺寸矩阵 (ControlSize: Mini → XL)")
                                    .leading(FormAvatar::circle("ML"))
                                    .subtitle("可折叠 FormRow · 点击左侧展开三角切换显示五档 Checkbox / Radio / Switch / Spinner")
                                    .expandable(
                                        "demo-form-size-row",
                                        self.form_row_expanded,
                                        move |next, _, cx| {
                                            e_fexp.update(cx, |this, cx| {
                                                this.form_row_expanded = next;
                                                cx.notify();
                                            });
                                        },
                                    )
                                    .body(
                                        div()
                                            .pt(px(4.0))
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(14.0))
                                            .children(
                                                [
                                                    (ControlSize::Mini, "Mini"),
                                                    (ControlSize::Small, "Sm"),
                                                    (ControlSize::Regular, "Rg"),
                                                    (ControlSize::Large, "Lg"),
                                                    (ControlSize::ExtraLarge, "XL"),
                                                ]
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, (sz, tag))| {
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .child(
                                                            Checkbox::new(
                                                                format!("sz-cb-{i}"),
                                                                CheckboxState::Checked,
                                                            )
                                                            .control_size(sz),
                                                        )
                                                        .child(
                                                            Radio::new(format!("sz-rd-{i}"), true)
                                                                .control_size(sz),
                                                        )
                                                        .child(
                                                            Switch::new(format!("sz-sw-{i}"), true)
                                                                .control_size(sz),
                                                        )
                                                        .child(Spinner::new().control_size(sz))
                                                        .child(
                                                            div()
                                                                .text_size(tokens.typography.caption1)
                                                                .text_color(tokens.text.tertiary)
                                                                .child(tag),
                                                        )
                                                }),
                                            ),
                                    )
                            })
                            .row(
                                FormRow::new("OS 27 多层应用图标 (AppIcon)")
                                    .subtitle("Light / Dark / Tinted 三态 · 48pt 纯硬件 G⁴ 对齐 OS 27 官方 7.63% 角顶点")
                                    .trailing(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Light),
                                            )
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Dark),
                                            )
                                            .child(
                                                AppIcon::new(IconName::Sparkles)
                                                    .size(px(48.0))
                                                    .style(AppIconStyle::Tinted),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        Disclosure::new("demo-disclosure", "macOS 27 高级储存与刻度详情 (Disclosure)", self.disclosure_open, chosen_height(25))
                            .on_toggle(move |open, _, _, cx| {
                                e_disc.update(cx, |this, cx| {
                                    this.disclosure_open = open;
                                    cx.notify();
                                });
                            })
                            .child(
                                StorageBar::new([
                                    StorageSegment::new("应用程序 240 GB", 0.24, Hsla::from(rgba(0xFF453AFF))),
                                    StorageSegment::new("文稿 180 GB", 0.19, Hsla::from(rgba(0xFF9F0AFF))),
                                    StorageSegment::new("开发者 120 GB", 0.13, Hsla::from(rgba(0x30D158FF))),
                                    StorageSegment::new("系统数据 98 GB", 0.10, Hsla::from(rgba(0x8E8E93FF))),
                                ]),
                            )
                            .child(
                                Slider::new("demo-tick-slider", tick_val)
                                    .label("刻度吸附密度 (Discrete Tick Slider)")
                                    .readout(format!("档位 {}", (tick_val * 4.0).round() as u32))
                                    .ticks(5)
                                    .on_change(move |v, _, cx| {
                                        e_tick.update(cx, |this, cx| {
                                            this.tick_density = v;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
            })
            .child(Separator::horizontal())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        ToolbarGroup::new()
                            .height(px(26.0))
                            .child(
                                Button::new("platter-back", "后退", chosen_height(20))
                                    .ghost()
                                    .circular(true)
                                    .leading_icon(
                                        Icon::new(IconName::ChevronLeft)
                                            .size(px(12.0))
                                            .color(tokens.text.primary),
                                    ),
                            )
                            .child(
                                Button::new("platter-fwd", "前进", chosen_height(20))
                                    .ghost()
                                    .circular(true)
                                    .leading_icon(
                                        Icon::new(IconName::ChevronRight)
                                            .size(px(12.0))
                                            .color(tokens.text.primary),
                                    ),
                            )
                            .child(Button::new("platter-share", "分享", chosen_height(20)).ghost()),
                    )
                    .child(
                        SegmentedControl::new(
                            "demo-segmented",
                            [
                                SegmentItem::new("clear", "Clear"),
                                SegmentItem::new("balanced", "Balanced"),
                                SegmentItem::new("tinted", "Tinted"),
                                SegmentItem::new("solid", "Solid"),
                            ],
                            self.segmented_demo_value.clone(),
                            active_size,
                        )
                        .on_change(move |val, _, cx| {
                            let val = val.clone();
                            entity_seg.update(cx, |this, cx| {
                                this.segmented_demo_value = val.clone();
                                this.last_action_log = format!("SegmentedControl 选中: {}", val).into();
                                cx.notify();
                            });
                        }),
                    ),
            )
    }

    fn render_inputs_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();
        let current_ime_text = self.ime_input.read(cx).value();

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(tokens.typography.subheading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("TextField · 中文 IME 候选框与中英文无衬线回退"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("点击下方输入框并切换微软拼音 / 搜狗输入法，检查 100%/125%/150% DPI 下候选框是否紧贴光标："),
                    )
                    .child(
                        TextField::new("ime-test-field", &self.ime_input, chosen_height(30))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("中文 IME 测试输入框"),
                    )
                    .child({
                        let e_cb = cx.entity().clone();
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div().flex_1().child(
                                    TextField::new("demo-search-field", &self.demo_search_input, chosen_height(25))
                                        .search()
                                        .clear_accessibility_label("清除搜索")
                                        .accessibility_label("搜索框"),
                                ),
                            )
                            .child(
                                div().flex_1().child(
                                    ComboBox::new(
                                        "demo-combo-box",
                                        &self.combo_input,
                                        [
                                            "SF Pro / PingFang SC".into(),
                                            "SF Pro Display / PingFang SC".into(),
                                            "SF Mono / PingFang SC".into(),
                                        ],
                                        chosen_height(25),
                                    )
                                    .on_select(move |val, _, cx| {
                                        e_cb.update(cx, |this, cx| {
                                            this.last_action_log =
                                                format!("ComboBox 选中: {}", val).into();
                                            cx.notify();
                                        });
                                    }),
                                ),
                            )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_start()
                            .gap(px(10.0))
                            .child(
                                div().flex_1().min_w(px(220.0)).child(
                                    SecureField::new("demo-secure-field", &self.secure_input, chosen_height(25))
                                        .accessibility_label("安全密钥输入框"),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(220.0)).child(
                                    TextField::new("demo-error-field", &self.ime_input, chosen_height(25))
                                        .error("示例校验提示：名称不能包含特殊路径字符"),
                                ),
                            ),
                    )
                    .child(
                        TextArea::new("demo-textarea", &self.textarea_input)
                            .min_height(px(76.0))
                            .accessibility_label("多行文本域"),
                    )
                    .child({
                        let e_tok = cx.entity().clone();
                        let e_tok_add = cx.entity().clone();
                        TokenField::new("demo-token-field", self.token_chips.clone(), chosen_height(20))
                            .placeholder("输入新标签回车添加，Backspace 删除末尾…")
                            .editable(&self.token_input, move |new_tok, _, cx| {
                                e_tok_add.update(cx, |this, cx| {
                                    this.token_chips.push(new_tok.clone());
                                    this.last_action_log = format!("新增 Token: {}", new_tok).into();
                                    cx.notify();
                                });
                            })
                            .on_remove(move |idx, _, cx| {
                                e_tok.update(cx, |this, cx| {
                                    if idx < this.token_chips.len() {
                                        let removed = this.token_chips.remove(idx);
                                        this.last_action_log = format!("移除 Token: {}", removed).into();
                                        cx.notify();
                                    }
                                });
                            })
                    })
                    .child(Separator::horizontal())
                    .child({
                        let e_date = cx.entity().clone();
                        let e_rng = cx.entity().clone();
                        let e_time = cx.entity().clone();
                        let e_ms = cx.entity().clone();
                        let e_num1 = cx.entity().clone();
                        let e_num2 = cx.entity().clone();
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("通用业务表单 · DatePicker / DateRangePicker / TimePicker / 可搜索 MultiSelect / 可键入 NumberField"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        DatePicker::new(
                                            "demo-date-picker",
                                            self.selected_date,
                                            chosen_height(25),
                                        )
                                        .today(CalendarDate::new(2026, 12, 30).expect("valid date"))
                                        .on_change(move |d, _, cx| {
                                            e_date.update(cx, |this, cx| {
                                                this.selected_date = d;
                                                this.last_action_log =
                                                    format!("DatePicker 选中: {}", d.format_iso())
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        DateRangePicker::new(
                                            "demo-date-range",
                                            self.selected_date_range,
                                            chosen_height(25),
                                        )
                                        .today(CalendarDate::new(2026, 12, 30).expect("valid date"))
                                        .on_change(move |r, _, cx| {
                                            e_rng.update(cx, |this, cx| {
                                                this.selected_date_range = r;
                                                this.last_action_log =
                                                    format!("DateRangePicker: {}", r.format_iso())
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        TimePicker::new(
                                            "demo-time-picker",
                                            self.selected_time,
                                            chosen_height(25),
                                        )
                                        .on_change(move |t, _, cx| {
                                            e_time.update(cx, |this, cx| {
                                                this.selected_time = t;
                                                this.last_action_log =
                                                    format!("TimePicker: {}", t.format(false))
                                                        .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        MultiSelect::new(
                                            "demo-multi-select",
                                            [
                                                MultiSelectOption::new("rust", "Rust")
                                                    .group("核心技术栈"),
                                                MultiSelectOption::new("gpui", "GPUI 0.3")
                                                    .group("核心技术栈"),
                                                MultiSelectOption::new("g4", "Hardware G⁴")
                                                    .group("视觉规范"),
                                                MultiSelectOption::new("sf", "SF Symbols")
                                                    .group("视觉规范"),
                                            ],
                                            self.multi_selected.clone(),
                                            chosen_height(25),
                                        )
                                        .searchable(&self.multi_search_input)
                                        .on_change(move |set, _, cx| {
                                            e_ms.update(cx, |this, cx| {
                                                this.multi_selected = set;
                                                this.last_action_log = format!(
                                                    "MultiSelect 已选 {} 项",
                                                    this.multi_selected.len()
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        NumberField::new(
                                            "demo-num-budget",
                                            self.number_budget,
                                            chosen_height(25),
                                        )
                                        .range(0.0, 99999.0)
                                        .step(50.0)
                                        .prefix("$")
                                        .editable(&self.number_budget_input)
                                        .on_change(move |v, _, cx| {
                                            e_num1.update(cx, |this, cx| {
                                                this.number_budget = v;
                                                this.last_action_log =
                                                    format!("NumberField 预算: ${v:.0}").into();
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .child(
                                        NumberField::new(
                                            "demo-num-zoom",
                                            self.number_zoom,
                                            chosen_height(25),
                                        )
                                        .range(50.0, 300.0)
                                        .step(25.0)
                                        .suffix("%")
                                        .on_change(move |v, _, cx| {
                                            e_num2.update(cx, |this, cx| {
                                                this.number_zoom = v;
                                                this.last_action_log =
                                                    format!("NumberField 缩放: {v:.0}%").into();
                                                cx.notify();
                                            });
                                        }),
                                    ),
                            )
                    })
                    .child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!(
                                "当前值长度: {} chars · 字体栈: {} -> [{}]",
                                current_ime_text.chars().count(),
                                fonts.ui_sans,
                                fonts.ui_sans_fallbacks.join(", ")
                            )),
                    ),
            )
    }

    fn render_lists_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let selected_id = self.state.selected_document_id;
        let docs = self.state.filtered_documents();

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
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
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("ListItem · Active 蓝 / Inactive 灰选中态与平滑滚动"),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!("共 {} 项（点击顶栏「模拟失焦」验证蓝变灰）", docs.len())),
                    ),
            )
            .child({
                let e_tbl = cx.entity().clone();
                let e_sort = cx.entity().clone();
                let rows = self.table.sorted_rows();
                let leaf_name = self.table.selected;
                let selected_index = rows.iter().position(|row| row.name == leaf_name);

                let e_tab_sel = cx.entity().clone();
                let e_tab_close = cx.entity().clone();
                let e_tab_add = cx.entity().clone();
                let e_split = cx.entity().clone();

                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        TabBar::new("demo-doc-tabs", self.doc_tabs.clone(), self.active_doc_tab.clone(), chosen_height(25))
                            .on_select(move |id, _, cx| {
                                let id = id.clone();
                                e_tab_sel.update(cx, |this, cx| {
                                    this.active_doc_tab = id.clone();
                                    this.last_action_log = format!("TabBar 切换: {}", id).into();
                                    cx.notify();
                                });
                            })
                            .on_close(move |id, _, cx| {
                                let id = id.clone();
                                e_tab_close.update(cx, |this, cx| {
                                    if this.doc_tabs.len() > 1 {
                                        this.doc_tabs.retain(|t| t.id != id);
                                        if this.active_doc_tab == id
                                            && let Some(first) = this.doc_tabs.first()
                                        {
                                            this.active_doc_tab = first.id.clone();
                                        }
                                        cx.notify();
                                    }
                                });
                            })
                            .on_add(move |_, cx| {
                                e_tab_add.update(cx, |this, cx| {
                                    let seq = this.next_tab_seq;
                                    this.next_tab_seq += 1;
                                    let new_id: SharedString = format!("tab-new-{}", seq).into();
                                    this.doc_tabs.push(TabBarItem::new(
                                        new_id.clone(),
                                        format!("untitled_{}.rs", seq),
                                    ));
                                    this.active_doc_tab = new_id;
                                    cx.notify();
                                });
                            })
                            .on_reorder({
                                let e_tab_re = cx.entity().clone();
                                move |from, to, _, cx| {
                                    e_tab_re.update(cx, |this, cx| {
                                        reorder_slice(&mut this.doc_tabs, from, to);
                                        this.last_action_log =
                                            format!("TabBar 拖拽排序: #{} → #{}", from + 1, to + 1)
                                                .into();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        div().h(px((176.0 * tokens.typography.scale.factor()).round())).child(
                            SplitPane::new("demo-split-pane", self.split_pane_width)
                                .min_leading(px(180.0))
                                .max_leading(px(520.0))
                                .on_resize(move |w, _, cx| {
                                    e_split.update(cx, |this, cx| {
                                        this.split_pane_width = w;
                                        cx.notify();
                                    });
                                })
                                .leading({
                                    let e_multi = cx.entity().clone();
                                    let e_col_w = cx.entity().clone();
                                    let date_col_w = self.table_date_col_w;
                                    TableView::new(
                                        "demo-table-view",
                                        [
                                            TableColumn::flex("名称"),
                                            TableColumn::fixed("状态", date_col_w),
                                            TableColumn::fixed("大小", px(72.0)).align_right(),
                                        ],
                                        rows.iter().enumerate().map(|(i, row)| {
                                            let badge_lbl = if i % 2 == 0 { "已同步" } else { "草稿" };
                                            let is_ok = i % 2 == 0;
                                            row.to_table_row().cell_widget(1, move |_, _, _| {
                                                let b = Badge::new(badge_lbl, chosen_height(20));
                                                if is_ok {
                                                    b.success().into_any_element()
                                                } else {
                                                    b.accent().into_any_element()
                                                }
                                            })
                                        }),
                                    )
                                    .selected_index(selected_index)
                                    .selected_indices(self.table_selected_rows.clone())
                                    .sort_column(self.table.column, self.table.ascending)
                                    .max_height(px(148.0))
                                    .resizable(true)
                                    .on_column_resize(move |col_idx, w, _, cx| {
                                        if col_idx == 1 {
                                            e_col_w.update(cx, |this, cx| {
                                                this.table_date_col_w = w;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_multi_select(move |set, _, cx| {
                                        e_multi.update(cx, |this, cx| {
                                            this.table_selected_rows = set;
                                            this.last_action_log = format!(
                                                "TableView 多选: {} 行（支持 Ctrl/Shift）",
                                                this.table_selected_rows.len()
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    })
                                    .on_select(move |idx, _, cx| {
                                        e_tbl.update(cx, |this, cx| {
                                            this.table.selected = rows[idx].name;
                                            cx.notify();
                                        });
                                    })
                                    .on_sort(move |column, _, cx| {
                                        e_sort.update(cx, |this, cx| {
                                            this.table.sort_by(column);
                                            let sorted = this.table.sorted_rows();
                                            this.table_selected_rows = sorted
                                                .iter()
                                                .position(|r| r.name == this.table.selected)
                                                .into_iter()
                                                .collect();
                                            cx.notify();
                                        });
                                    })
                                })
                                .trailing(
                                    div()
                                        .relative()
                                        .size_full()
                                        .p(px(12.0))
                                        .rounded(tokens.radius.card)
                                        .flex()
                                        .flex_col()
                                        .justify_between()
                                        .child(continuous_layer(
                                            tokens.corner(tokens.radius.card),
                                            Some(tokens.surface.l1_subtle),
                                            Some((tokens.border.subtle, grid.hairline())),
                                            None,
                                        ))
                                        .child(
                                            div()
                                                .relative()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .text_size(tokens.typography.body_sm)
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .child(leaf_name),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(tokens.typography.caption)
                                                        .text_color(tokens.text.secondary)
                                                        .child("拖动左侧 1px 分割线实时调整 SplitPane 面板宽度。"),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .relative()
                                                .text_size(tokens.typography.caption)
                                                .text_color(tokens.text.tertiary)
                                                .child(format!(
                                                    "左栏宽度: {:.0}px",
                                                    f32::from(self.split_pane_width)
                                                )),
                                        ),
                                ),
                        ),
                    )
                    .child({
                        let e_pb = cx.entity().clone();
                        PathBar::new(
                            "demo-path-bar",
                            ["Macintosh HD", "sarmg", "macos-ui", "crates", leaf_name],
                            chosen_height(25),
                        )
                        .on_navigate(move |idx, _, cx| {
                            e_pb.update(cx, |this, cx| {
                                this.last_action_log = format!("PathBar 跳转至层级 #{}", idx).into();
                                cx.notify();
                            });
                        })
                    })
            })
            .child(Separator::horizontal())
            .child({
                let e_vl = cx.entity().clone();
                let e_tr_sel = cx.entity().clone();
                let e_tr_tog = cx.entity().clone();
                let e_bc = cx.entity().clone();
                let e_pg = cx.entity().clone();
                let sel_vl = self.virtual_selected;
                let tokens_vl = tokens.clone();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .child(
                                Breadcrumb::new(
                                    "demo-breadcrumb",
                                    [
                                        BreadcrumbItem::new("home", "工作区").icon(IconName::Folder),
                                        BreadcrumbItem::new("crates", "crates"),
                                        BreadcrumbItem::new("ui-kit", "ui-kit"),
                                        BreadcrumbItem::new("collection", "collection"),
                                        BreadcrumbItem::new("vl", "virtual_list.rs")
                                            .icon(IconName::Document),
                                    ],
                                )
                                .max_visible(4)
                                .on_select(move |id, _, cx| {
                                    e_bc.update(cx, |this, cx| {
                                        this.last_action_log =
                                            format!("Breadcrumb 跳转: {}", id).into();
                                        cx.notify();
                                    });
                                }),
                            )
                            .child(
                                Pagination::new(
                                    "demo-pagination",
                                    self.pagination_page,
                                    12,
                                    chosen_height(25),
                                )
                                .on_change(move |page, _, cx| {
                                    e_pg.update(cx, |this, cx| {
                                        this.pagination_page = page;
                                        this.last_action_log =
                                            format!("Pagination 切换至第 {} 页", page).into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(260.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(tokens.typography.caption)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("VirtualList · 10,000 行按需虚拟化渲染（支持方向键）"),
                                    )
                                    .child(
                                        VirtualList::new("demo-virtual-list", 10_000, move |idx, is_sel, _, _| {
                                            let fg = if is_sel {
                                                tokens_vl.control.selection_text
                                            } else {
                                                tokens_vl.text.primary
                                            };
                                            let sub_fg = if is_sel {
                                                tokens_vl.control.selection_text.opacity(0.8)
                                            } else {
                                                tokens_vl.text.tertiary
                                            };
                                            let e_click = e_vl.clone();
                                            div()
                                                .id(format!("vl-row-{}", idx))
                                                .h(px(28.0))
                                                .w_full()
                                                .px(px(10.0))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .when(is_sel, |r| r.bg(tokens_vl.control.selection_bg))
                                                .on_click(move |_, _, cx| {
                                                    e_click.update(cx, |this, cx| {
                                                        this.virtual_selected = Some(idx);
                                                        this.last_action_log = format!(
                                                            "VirtualList 选中第 #{} 行",
                                                            idx + 1
                                                        )
                                                        .into();
                                                        cx.notify();
                                                    });
                                                })
                                                .child(
                                                    div()
                                                        .text_size(tokens_vl.typography.body_sm)
                                                        .text_color(fg)
                                                        .child(format!("事件日志条目 #{:05}", idx + 1)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(tokens_vl.typography.caption1)
                                                        .text_color(sub_fg)
                                                        .child(format!("{} ms", (idx * 7) % 120 + 4)),
                                                )
                                                .into_any_element()
                                        })
                                        .height(px(168.0))
                                        .selected_index(sel_vl)
                                        .on_select({
                                            let e_vl_k = cx.entity().clone();
                                            move |idx, _, cx| {
                                                e_vl_k.update(cx, |this, cx| {
                                                    this.virtual_selected = Some(idx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(240.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(tokens.typography.caption)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tokens.text.secondary)
                                            .child("TreeView · 独立多选层级树（支持方向键展开/折叠）"),
                                    )
                                    .child(
                                        TreeView::new(
                                            "demo-tree-view",
                                            [TreeNode::branch(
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
                                                            TreeNode::leaf("ui-platform", "ui-platform")
                                                                .icon(IconName::Gear),
                                                        ],
                                                    )
                                                    .icon(IconName::Folder),
                                                    TreeNode::leaf("cargo", "Cargo.toml")
                                                        .icon(IconName::Document),
                                                ],
                                            )
                                            .icon(IconName::Folder)],
                                        )
                                        .expanded_ids(self.tree_expanded.clone())
                                        .selected_ids(self.tree_selected.clone())
                                        .on_toggle(move |id, exp, _, cx| {
                                            e_tr_tog.update(cx, |this, cx| {
                                                if exp {
                                                    this.tree_expanded.insert(id);
                                                } else {
                                                    this.tree_expanded.remove(&id);
                                                }
                                                cx.notify();
                                            });
                                        })
                                        .on_select(move |set, _, cx| {
                                            e_tr_sel.update(cx, |this, cx| {
                                                this.tree_selected = set;
                                                this.last_action_log = format!(
                                                    "TreeView 选中 {} 项",
                                                    this.tree_selected.len()
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        })
                                        .on_move({
                                            let e_tr_mv = cx.entity().clone();
                                            move |from, to, _, cx| {
                                                e_tr_mv.update(cx, |this, cx| {
                                                    this.last_action_log = format!(
                                                        "TreeView 拖拽节点: {} → {}",
                                                        from, to
                                                    )
                                                    .into();
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    ),
                            ),
                    )
                    .child({
                        let e_ms = cx.entity().clone();
                        let ratios = self.multi_pane_ratios.clone();
                        let pane_card = |label: &str, pct: f32| {
                            div()
                                .size_full()
                                .p(px(10.0))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(tokens.text.primary)
                                        .child(label.to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption1)
                                        .text_color(tokens.text.tertiary)
                                        .child(format!("{:.0}% 宽度", pct * 100.0)),
                                )
                                .into_any_element()
                        };
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("MultiSplitPane · 三栏比例工作台（拖拽任意分割线调整）"),
                            )
                            .child(
                                l1_card(&tokens, grid)
                                    .w_full()
                                    .h(px(76.0))
                                    .overflow_hidden()
                                    .child(
                                        MultiSplitPane::new(
                                            "demo-multi-split",
                                            [
                                                pane_card("导航栏", ratios.first().copied().unwrap_or(0.28)),
                                                pane_card("主编辑区", ratios.get(1).copied().unwrap_or(0.44)),
                                                pane_card("检查器", ratios.get(2).copied().unwrap_or(0.28)),
                                            ],
                                            ratios,
                                        )
                                        .on_resize(move |next, _, cx| {
                                            e_ms.update(cx, |this, cx| {
                                                this.multi_pane_ratios = next;
                                                cx.notify();
                                            });
                                        }),
                                    ),
                            )
                    })
            })
            .child(Separator::horizontal())
            .child(
                div()
                    .id("gallery-doc-list")
                    .h(px(320.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .children(docs.into_iter().map(|doc| {
                                let id = doc.id;
                                let title = doc.title.clone();
                                let subtitle = doc.subtitle.clone();
                                let badge = doc.badge.clone();
                                let entity = cx.entity().clone();

                                ListItem::new(format!("doc-row-{}", id), title.clone())
                                    .subtitle(subtitle)
                                    .badge(badge)
                                    .selected(selected_id == Some(id))
                                    .on_click(move |_, _, cx| {
                                        let t = title.clone();
                                        entity.update(cx, |this, cx| {
                                            this.state.dispatch(AppCommand::SelectDocument(id));
                                            this.last_action_log =
                                                format!("选中列表项: {}", t).into();
                                            cx.notify();
                                        });
                                    })
                            })),
                    ),
            )
    }

    fn render_overlays_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let modal_handle = self.modal_handle.clone();
        let sheet_handle = self.sheet_handle.clone();
        let stacked_handle = self.stacked_alert_handle.clone();
        let save_handle = self.save_dialog_handle.clone();
        let entity_pop = cx.entity().clone();

        l1_card(&tokens, grid)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(tokens.typography.subheading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Popover, Modal & ToastBanner · L2 悬浮层、锚定防溢出与焦点陷阱"),
            )
            .when(self.show_toast, |card| {
                let e_toast = cx.entity().clone();
                let e_act = cx.entity().clone();
                card.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap(px(14.0))
                        .child(
                            div().w(px(350.0)).child(
                                NotificationStack::new("demo-notif-stack")
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-banner",
                                            "GPUI macOS 27 Kit",
                                            "已同步 Liquid Glass 控件库、G⁴ 连续圆角与可操作通知栈。",
                                        )
                                        .action(
                                            ToastAction::new("查看详情", move |_, cx| {
                                                e_act.update(cx, |this, cx| {
                                                    this.last_action_log =
                                                        "点击通知操作按钮：查看详情".into();
                                                    cx.notify();
                                                });
                                            })
                                            .primary(),
                                        )
                                        .on_dismiss(move |_, cx| {
                                            e_toast.update(cx, |this, cx| {
                                                this.show_toast = false;
                                                cx.notify();
                                            });
                                        }),
                                    )
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-2",
                                            "编译完成",
                                            "全工作区单元测试与 Clippy 零警告通过。",
                                        )
                                        .icon(IconName::CheckCircle)
                                        .icon_style(AppIconStyle::Dark)
                                        .timestamp("1 分钟前"),
                                    )
                                    .banner(
                                        ToastBanner::new(
                                            "demo-toast-3",
                                            "资产同步",
                                            "已加载 48 枚矢量 SF 风格图标与 OS 27 多层图标。",
                                        )
                                        .icon(IconName::Folder)
                                        .icon_style(AppIconStyle::Tinted)
                                        .timestamp("3 分钟前"),
                                    ),
                            ),
                        )
                        .child(
                            UtilityPanel::new("检视器 HUD (Utility Panel)")
                                .width(px(264.0))
                                .child(
                                    div()
                                        .text_size(tokens.typography.caption)
                                        .text_color(tokens.text.secondary)
                                        .child("28pt 紧凑标题栏 + 10pt 小号红绿灯，适合浮动属性检查器与工具面板。"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(tokens.typography.caption)
                                                .text_color(tokens.text.primary)
                                                .child("实时网格吸附"),
                                        )
                                        .child(
                                            Switch::new("hud-snap-sw", true)
                                                .control_size(ControlSize::Small),
                                        ),
                                ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        Popover::new("demo-popover")
                            .anchor(PopoverAnchor::BottomLeft)
                            .arrow(true)
                            .trigger(
                                Button::new("demo-popover-btn", "带箭头 L2 Popover ▾", chosen_height(25))
                                    .secondary(),
                            )
                            .content(move |pop_state, _window, cx| {
                                let pop_entity = cx.entity().clone();
                                let e = entity_pop.clone();
                                let _ = pop_state;
                                div()
                                    .w(px(260.0))
                                    .p(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("L2 锚定弹出层"),
                                    )
                                    .child(
                                        div()
                                            .text_size(cx.theme_tokens().typography.body_sm)
                                            .text_color(cx.theme_tokens().text.secondary)
                                            .child("复用 gpui-base 视口防溢出翻转、Esc 关闭与焦点恢复；采用纯硬件 G⁴ 单像素细线轮廓与柔和投影。"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .justify_end()
                                            .child(
                                                Button::new("pop-close-btn", "知道了", chosen_height(20))
                                                    .primary()
                                                    .on_click(move |_, window, cx| {
                                                        pop_entity.update(cx, |s, cx| {
                                                            s.dismiss(window, cx);
                                                        });
                                                        e.update(cx, |this, cx| {
                                                            this.last_action_log =
                                                                "已关闭 Popover 并恢复焦点".into();
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    )
                            }),
                    )
                    .child(
                        Popover::new("demo-nsmenu-popover")
                            .menu_style()
                            .track_focus(&self.demo_menu_focus)
                            .anchor(PopoverAnchor::BottomLeft)
                            .trigger(
                                Button::new("demo-nsmenu-btn", "打开 macOS 27 菜单 ▾", chosen_height(25))
                                    .tinted(),
                            )
                            .content({
                                let e_menu = cx.entity().clone();
                                let menu_focus = self.demo_menu_focus.clone();
                                move |_, _, cx| {
                                    let pop_e = cx.entity().clone();
                                    let p1 = pop_e.clone();
                                    let p2 = pop_e.clone();
                                    let p3 = pop_e.clone();
                                    let p4 = pop_e.clone();
                                    let p5 = pop_e.clone();
                                    let e1 = e_menu.clone();
                                    let e2 = e_menu.clone();
                                    let e3 = e_menu.clone();
                                    let e4 = e_menu.clone();
                                    let e5 = e_menu.clone();
                                    let platform = PlatformContext::global(cx);
                                    let sc_open = platform
                                        .format_display_shortcut(&LogicalShortcut::primary("o"));
                                    let sc_copy = platform.format_display_shortcut(
                                        &LogicalShortcut::new(
                                            &[LogicalModifier::Secondary, LogicalModifier::Primary],
                                            "c",
                                        ),
                                    );
                                    let sc_del = platform.format_display_shortcut(
                                        &LogicalShortcut::primary("backspace"),
                                    );
                                    MenuList::new()
                                        .keyboard_navigation("demo-menu-selection", &menu_focus)
                                        .min_width(px(220.0))
                                        .header("文档操作")
                                        .item(
                                            MenuItem::new("m-open", "打开文件")
                                                .checked(true)
                                                .shortcut(sc_open)
                                                .on_select(move |w, cx| {
                                                    p1.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e1.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 打开文件".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(
                                            MenuItem::new("m-grid", "显示参考网格（混合态）")
                                                .mixed(true)
                                                .on_select(move |w, cx| {
                                                    p4.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e4.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 切换混合态网格".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(
                                            MenuItem::new("m-copy", "复制路径")
                                                .shortcut(sc_copy)
                                                .on_select(move |w, cx| {
                                                    p2.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e2.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 复制路径".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(MenuItem::submenu(
                                            "m-export-sub",
                                            "导出为",
                                            vec![
                                                MenuEntry::Item(
                                                    MenuItem::new("m-exp-png", "超清 PNG (2×)")
                                                        .checked(true)
                                                        .on_select(move |w, cx| {
                                                            p5.update(cx, |s, cx| s.dismiss(w, cx));
                                                            e5.update(cx, |this, cx| {
                                                                this.last_action_log =
                                                                    "子菜单: 导出为超清 PNG".into();
                                                                cx.notify();
                                                            });
                                                        }),
                                                ),
                                                MenuEntry::Item(MenuItem::new("m-exp-svg", "矢量 SVG")),
                                                MenuEntry::Separator,
                                                MenuEntry::Item(MenuItem::new("m-exp-pdf", "印刷 PDF")),
                                            ],
                                        ))
                                        .separator()
                                        .header("危险操作")
                                        .item(
                                            MenuItem::new("m-del", "移到废纸篓")
                                                .destructive()
                                                .shortcut(sc_del)
                                                .on_select(move |w, cx| {
                                                    p3.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e3.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 移到废纸篓".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                }
                            }),
                    )
                    .child(
                        Button::new("demo-open-modal", "打开 Modal 模态框…", chosen_height(25))
                            .primary()
                            .on_click(move |_, window, cx| {
                                modal_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-sheet", "Window Sheet ▾", chosen_height(25))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                sheet_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-stacked", "Stacked Alert…", chosen_height(25))
                            .destructive_tinted()
                            .on_click(move |_, window, cx| {
                                stacked_handle.open(window, cx);
                            }),
                    )
                    .child(
                        Button::new("demo-open-save", "Save Dialog…", chosen_height(25))
                            .tinted()
                            .on_click(move |_, window, cx| {
                                save_handle.open(window, cx);
                            }),
                    )
                    .child({
                        let platform = PlatformContext::global(cx);
                        let sc_i = platform.format_display_shortcut(&LogicalShortcut::primary("i"));
                        div()
                            .id("demo-tooltip-trigger")
                            .tooltip(Tooltip::builder_with_shortcut(
                                "macOS 27 Tooltip（悬浮提示）",
                                sc_i,
                            ))
                            .child(
                                Button::new("demo-tooltip-btn", "悬浮查看 Tooltip", chosen_height(25))
                                    .glass(),
                            )
                    }),
            )
            .child({
                let platform = PlatformContext::global(cx);
                let sc_k = platform.format_display_shortcut(&LogicalShortcut::primary("k"));
                GroupBox::new()
                    .title("macOS 27 GroupBox & Tooltip 预览")
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.body_sm)
                                    .text_color(tokens.text.secondary)
                                    .child("官方 macOS 27 GroupBox 采用 3% 半透明凹槽、10pt G⁴ 圆角与 1px 物理细线。"),
                            )
                            .child(Tooltip::new("macOS 27 Tooltip").shortcut(sc_k)),
                    )
            })
            .child({
                let e_ctx1 = cx.entity().clone();
                let e_ctx2 = cx.entity().clone();
                let e_acc = cx.entity().clone();
                let acc_open = self.accordion_open.clone();
                let ctx_spec = tokens.corner(tokens.radius.card);
                let hairline = grid.hairline();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        ContextMenu::new(
                            "demo-context-menu",
                            div()
                                .relative()
                                .w_full()
                                .px(px(14.0))
                                .py(px(12.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(continuous_layer(
                                    ctx_spec,
                                    Some(tokens.surface.l1_subtle),
                                    Some((tokens.border.hairline, hairline)),
                                    None,
                                ))
                                .child(
                                    div()
                                        .relative()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            SvgIcon::from_path_data(
                                                "M12 2 L15 9 L22 12 L15 15 L12 22 L9 15 L2 12 L9 9 Z",
                                                24.0,
                                            )
                                            .size(px(16.0))
                                            .color(tokens.control.accent_tinted_text),
                                        )
                                        .child(
                                            div()
                                                .text_size(tokens.typography.body_sm)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(tokens.text.primary)
                                                .child("ContextMenu + SvgIcon 交互区：在此区域点击鼠标右键打开 L2 菜单"),
                                        ),
                                )
                                .child(
                                    div()
                                        .relative()
                                        .text_size(tokens.typography.caption1)
                                        .text_color(tokens.text.tertiary)
                                        .child("右键点击"),
                                ),
                        )
                        .menu(move |_, _| {
                            let c1 = e_ctx1.clone();
                            let c2 = e_ctx2.clone();
                            vec![
                                MenuEntry::Item(
                                    MenuItem::new("ctx-copy", "复制 G⁴ 曲率参数")
                                        .shortcut("⌘C")
                                        .on_select(move |_, cx| {
                                            c1.update(cx, |this, cx| {
                                                this.last_action_log =
                                                    "ContextMenu: 已复制 G⁴ 曲率参数".into();
                                                cx.notify();
                                            });
                                        }),
                                ),
                                MenuEntry::Separator,
                                MenuEntry::Item(
                                    MenuItem::new("ctx-reset", "重置默认视图")
                                        .destructive()
                                        .on_select(move |_, cx| {
                                            c2.update(cx, |this, cx| {
                                                this.last_action_log =
                                                    "ContextMenu: 已重置默认视图".into();
                                                cx.notify();
                                            });
                                        }),
                                ),
                            ]
                        }),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                Banner::new("Banner 信息提示 · 已启用全局 UiLocale 与自定义品牌色")
                                    .description("支持 Info / Success / Warning / Destructive 四套语义样式，深浅模式自动对齐。")
                                    .info(),
                            )
                            .child(
                                Banner::new("构建与视觉校验已全部通过")
                                    .success(),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(12.0))
                            .child(
                                div().flex_1().min_w(px(240.0)).child(
                                    l1_card(&tokens, grid).child(
                                        EmptyState::new()
                                            .icon(IconName::Inbox)
                                            .title("EmptyState 空状态占位")
                                            .description("当搜索过滤无结果或列表尚未载入数据时展示。"),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(240.0)).child(
                                    l1_card(&tokens, grid)
                                        .p(px(14.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .text_size(tokens.typography.caption)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(tokens.text.secondary)
                                                .child("Skeleton 骨架加载占位"),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.0))
                                                .child(Skeleton::circle(px(34.0)))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(6.0))
                                                        .child(Skeleton::line(px(12.0)).width(px(120.0)))
                                                        .child(Skeleton::line(px(10.0))),
                                                ),
                                        )
                                        .child(Skeleton::line(px(10.0)))
                                        .child(Skeleton::line(px(10.0)).width(px(160.0))),
                                ),
                            ),
                    )
                    .child(
                        Accordion::new(
                            "demo-accordion",
                            [
                                AccordionItem::new(
                                    "acc-arch",
                                    "Accordion 折叠手风琴 · 通用组件库扩展能力",
                                    acc_open.contains("acc-arch"),
                                    div()
                                        .text_size(tokens.typography.body_sm)
                                        .text_color(tokens.text.secondary)
                                        .child("已内置 CommandPalette、ContextMenu、VirtualList、增强 TableView、TreeView、DatePicker、MultiSelect、NumberField、SvgIcon 与 UiLocale。"),
                                )
                                .subtitle("P0–P2"),
                                AccordionItem::new(
                                    "acc-theme",
                                    "主题与国际化 · Custom Accent & Locale",
                                    acc_open.contains("acc-theme"),
                                    div()
                                        .text_size(tokens.typography.body_sm)
                                        .text_color(tokens.text.secondary)
                                        .child("支持任意自定义品牌主色（AccentColor::custom_hex）与中英文全局文案热切换。"),
                                )
                                .subtitle("i18n"),
                            ],
                        )
                        .on_toggle(move |id, open, _, cx| {
                            e_acc.update(cx, |this, cx| {
                                if open {
                                    this.accordion_open.insert(id);
                                } else {
                                    this.accordion_open.remove(&id);
                                }
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        l1_card(&tokens, grid)
                            .w_full()
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.secondary)
                                    .child("MarkdownView & CodeBlock · 富文档渲染 + 语法高亮 + 一键复制"),
                            )
                            .child(MarkdownView::new(
                                "demo-markdown-view",
                                "### macOS 27 通用桌面 UI 套件\n支持 **纯硬件 G⁴ 连续曲率**、内联 `CodeBlock` 一键复制与 `open_mac_window` 启动器：\n- 已集成 **DateRangePicker** / **TimePicker** / 可搜索 **MultiSelect**\n- 支持 **TabBar** / **TreeView** 拖拽与 **ImageWell** 系统文件拖放\n> 零额外依赖，原生编译到单文件可执行程序。\n```rust\n// 一行创建透明无边框 G⁴ 窗口\nlet handle = open_mac_window(MacWindowConfig::default(), cx, |w, cx| App::new(w, cx));\n```",
                            ))
                            .child(
                                CodeBlock::new(
                                    "demo-code-block",
                                    "pub fn validate(name: &str, budget: f64) -> FormValidator {\n    FormValidator::new()\n        .required(\"name\", name, \"名称必填\")\n        .number_range(\"budget\", budget, 0.0, 50000.0, \"预算超限\")\n}",
                                )
                                .language("rust"),
                            ),
                    )
            })
    }

    fn render_dpi_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline_f32: f32 = grid.hairline().into();
        let hairline = grid.hairline();

        let render_curve_card = |title: &'static str,
                                 subtitle: &'static str,
                                 radius: gpui::Pixels| {
            let spec = ContinuousCornerSpec::new(radius, CornerCurve::AppleHardwareG4);
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .h(px(156.0))
                        .child(curvature_comb_preview(
                            spec,
                            tokens.surface.l1_subtle,
                            tokens.text.primary,
                            tokens.control.accent,
                            tokens.text.tertiary.opacity(0.65),
                            vec![px(8.0), px(16.0)],
                            hairline,
                        )),
                )
                .child(
                    div()
                        .text_size(tokens.typography.body)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens.text.primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(tokens.typography.caption)
                        .text_color(tokens.text.secondary)
                        .child(subtitle),
                )
        };

        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                l1_card(&tokens, grid)
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mac 硬件纯 G⁴ 连续圆角（实时曲率梳 κ(s) + 法向等距内壳 C + t·N_in）"),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("全系统统一采用 Mac mini / Studio 纯硬件 G⁴（α = 0.0，d = 1.8243R）：曲率从直边 0 平滑爬升至 45° 顶点 1/R，内层采用严格法向等距偏移，全角度壁厚处处相等无月牙畸变。"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(14.0))
                            .child(render_curve_card(
                                "紧凑卡片 R = 16px",
                                "d ≈ 29.2px · 8px / 16px 同心内壳",
                                px(16.0),
                            ))
                            .child(render_curve_card(
                                "悬浮面板 R = 26px",
                                "d ≈ 47.4px · 窗口 / 弹窗标准半径",
                                px(26.0),
                            ))
                            .child(render_curve_card(
                                "大圆角壳体 R = 36px",
                                "d ≈ 65.7px · 45° 零圆弧纯 G⁴ 拼接",
                                px(36.0),
                            )),
                    ),
            )
            .child(
                l1_card(&tokens, grid)
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!(
                                "多 DPI 物理像素发丝线验收标尺（当前缩放: {}% · 1 物理像素 = {:.4} logical px）",
                                grid.scale_percent(),
                                hairline_f32
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("精确 1 物理像素 hairline（125% / 150% 下仍保持单像素锐利不发灰）："),
                            )
                            .child(Separator::horizontal()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(tokens.typography.caption)
                                    .text_color(tokens.text.secondary)
                                    .child("对照组：未对齐的逻辑 1.0px 线条（125% / 150% 下抗锯齿变粗）："),
                            )
                            .child(div().w_full().h(px(1.0)).bg(tokens.border.hairline)),
                    ),
            )
    }

    fn create_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.modal_input.read(cx).value();
        let title = match raw.trim() {
            "" => "未命名新建文档",
            name => name,
        };
        self.state.dispatch(AppCommand::CreateDocument {
            title: title.into(),
            tag: "New".into(),
        });
        self.modal_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.last_action_log = format!("已创建条目: {}", title).into();
        cx.notify();
    }

    fn render_modal(&self, outer_radius: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel_handle = self.modal_handle.clone();
        let confirm_handle = self.modal_handle.clone();
        let keyboard_entity = cx.entity();
        let entity = cx.entity().clone();

        Modal::new("gallery-create-modal", self.modal_handle.clone(), "新建验收条目")
            .backdrop_radius(outer_radius)
            .initial_focus(self.modal_input.read(cx).focus_handle(cx))
            .on_confirm(move |window, cx| {
                if keyboard_entity.read(cx).modal_input.read(cx).is_composing() {
                    return false;
                }
                keyboard_entity.update(cx, |this, cx| this.create_document(window, cx));
                true
            })
            .icon_symbol(IconName::Sparkles)
            .description("本模态框基于 gpui-base::Dialog（内置焦点陷阱、Esc 关闭、遮罩点击关闭），采用 macOS 27 26pt 纯硬件 G⁴ 同心液态玻璃。")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        TextField::new("modal-doc-title", &self.modal_input, chosen_height(30))
                            .clearable(true)
                            .clear_accessibility_label("清除文本")
                            .accessibility_label("条目名称"),
                    ),
            )
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        Button::new("modal-cancel", "取消", chosen_height(30))
                            .secondary()
                            .on_click(move |_, window, cx| {
                                cancel_handle.close(window, cx);
                            }),
                    )
                    .child(
                        Button::new("modal-confirm", "创建条目", chosen_height(30))
                            .primary()
                            .on_click(move |_, window, cx| {
                                entity.update(cx, |this, cx| this.create_document(window, cx));
                                confirm_handle.close(window, cx);
                            }),
                    ),
            )
    }

    fn render_sheet_modal(&self, outer_radius: Pixels, _cx: &mut Context<Self>) -> impl IntoElement {
        let close_handle = self.sheet_handle.clone();
        Modal::new("gallery-window-sheet", self.sheet_handle.clone(), "窗口工作表 (Window Sheet)")
            .backdrop_radius(outer_radius)
            .sheet(true)
            .icon_symbol(IconName::Folder)
            .icon_style(AppIconStyle::Dark)
            .description("遵循 Apple macOS 27 窗口顶部滑入式 Sheet 呈现，适用于文档级设置与导入导出。")
            .footer(
                Button::new("sheet-done", "完成", chosen_height(30))
                    .primary()
                    .on_click(move |_, window, cx| {
                        close_handle.close(window, cx);
                    }),
            )
    }

    fn render_stacked_alert(
        &self,
        outer_radius: Pixels,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cancel_handle = self.stacked_alert_handle.clone();
        let confirm_handle = self.stacked_alert_handle.clone();
        Modal::new(
            "gallery-stacked-alert",
            self.stacked_alert_handle.clone(),
            "要重置工作区布局吗？",
        )
        .backdrop_radius(outer_radius)
        .width(px(310.0))
        .opaque_surface(true)
        .stacked_footer(true)
        .icon_symbol(IconName::Warning)
        .icon_style(AppIconStyle::Tinted)
        .description("Apple 27 Stacked Alert 采用全宽纵向堆叠按钮，适合三选一或高风险确认场景。")
        .footer(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    Button::new("stacked-reset", "重置为默认布局", chosen_height(30))
                        .destructive()
                        .full_width(true)
                        .on_click(move |_, window, cx| {
                            confirm_handle.close(window, cx);
                        }),
                )
                .child(
                    Button::new("stacked-cancel", "取消", chosen_height(30))
                        .secondary()
                        .full_width(true)
                        .on_click(move |_, window, cx| {
                            cancel_handle.close(window, cx);
                        }),
                ),
        )
    }

    fn render_save_dialog(&self, outer_radius: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let e_loc = cx.entity().clone();
        let e_save = cx.entity().clone();
        SaveDialog::new(
            "gallery-save-dialog",
            self.save_dialog_handle.clone(),
            &self.save_filename_input,
            [
                PopUpOption::new("desktop", "桌面 (Desktop)"),
                PopUpOption::new("documents", "文稿 (Documents)"),
                PopUpOption::new("icloud", "iCloud 云盘"),
            ],
            self.save_location.clone(),
        )
        .backdrop_radius(outer_radius)
        .on_location_change(move |loc, _, cx| {
            e_loc.update(cx, |this, cx| {
                this.save_location = loc;
                cx.notify();
            });
        })
        .on_save(move |name, loc, _, cx| {
            e_save.update(cx, |this, cx| {
                this.last_action_log = format!("SaveDialog 已存储: {} → {}", name, loc).into();
                cx.notify();
            });
        })
    }
}

impl Render for GalleryApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let fonts = PlatformContext::global(cx).font_stack();
        let is_maximized = window.is_maximized();
        let is_dark = tokens.mode.is_dark();
        let is_active = tokens.activity.is_active();
        let outer_radius = self.effective_outer_radius(window);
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
        .child({
            let e_cp_close = cx.entity().clone();
            let e_cp_dark = cx.entity().clone();
            let e_cp_light = cx.entity().clone();
            let e_cp_teal = cx.entity().clone();
            let e_cp_en = cx.entity().clone();
            let e_cp_zh = cx.entity().clone();
            let e_cp_list = cx.entity().clone();
            CommandPalette::new(
                "gallery-cmd-palette",
                self.command_palette_open,
                &self.command_input,
                [
                    CommandItem::new("cmd-dark", "切换深色外观")
                        .subtitle("采用半透明着色色块与碳黑表面")
                        .category("外观")
                        .keywords("dark mode theme")
                        .icon(IconName::Moon)
                        .on_run(move |window, cx| {
                            e_cp_dark.update(cx, |this, cx| {
                                this.set_appearance(AppearancePreference::Dark, window, cx);
                            });
                        }),
                    CommandItem::new("cmd-light", "切换浅色外观")
                        .subtitle("还原纯净浅灰与高对比控件")
                        .category("外观")
                        .keywords("light mode theme")
                        .icon(IconName::Sun)
                        .on_run(move |window, cx| {
                            e_cp_light.update(cx, |this, cx| {
                                this.set_appearance(AppearancePreference::Light, window, cx);
                            });
                        }),
                    CommandItem::new("cmd-teal", "应用自定义品牌色：青色 (#00C7BE)")
                        .category("主题")
                        .keywords("custom accent brand teal")
                        .icon(IconName::Sparkles)
                        .on_run(move |_, cx| {
                            e_cp_teal.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|t, cx| {
                                    t.set_custom_accent(0x00C7BE, cx);
                                });
                                this.last_action_log = "CommandPalette: 已切换自定义青色".into();
                                cx.notify();
                            });
                        }),
                    CommandItem::new("cmd-locale-en", "Switch Locale to English (en-US)")
                        .category("国际化")
                        .keywords("locale i18n english")
                        .icon(IconName::Gear)
                        .on_run(move |_, cx| {
                            e_cp_en.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|t, cx| {
                                    t.set_locale(UiLocale::en_us(), cx);
                                });
                                this.last_action_log = "Locale switched to en-US".into();
                                cx.notify();
                            });
                        }),
                    CommandItem::new("cmd-locale-zh", "切换界面语言为简体中文 (zh-CN)")
                        .category("国际化")
                        .keywords("locale i18n chinese")
                        .icon(IconName::Gear)
                        .on_run(move |_, cx| {
                            e_cp_zh.update(cx, |this, cx| {
                                cx.update_global::<ThemeState, _>(|t, cx| {
                                    t.set_locale(UiLocale::zh_cn(), cx);
                                });
                                this.last_action_log = "界面语言已切换为 zh-CN".into();
                                cx.notify();
                            });
                        }),
                    CommandItem::new("cmd-goto-list", "跳转到 List & Scroll（虚拟化表格与树）")
                        .category("导航")
                        .keywords("table virtual list tree breadcrumb pagination")
                        .icon(IconName::Folder)
                        .on_run(move |_, cx| {
                            e_cp_list.update(cx, |this, cx| {
                                this.state.dispatch(AppCommand::SelectSection(SidebarSection::ListsAndScroll));
                                cx.notify();
                            });
                        }),
                ],
            )
            .on_close(move |window, cx| {
                e_cp_close.update(cx, |this, cx| {
                    this.command_palette_open = false;
                    this.command_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    cx.notify();
                });
            })
        });

        let (outer_stroke, inner_specular) = match (is_dark, is_active) {
            (false, true) => (
                Some((Hsla::from(rgba(0x00000020)), hairline)),
                None,
            ),
            (false, false) => (
                Some((Hsla::from(rgba(0x00000016)), hairline)),
                None,
            ),
            (true, true) => (
                Some((Hsla::from(rgba(0xFFFFFF1C)), hairline)),
                None,
            ),
            (true, false) => (
                Some((Hsla::from(rgba(0xFFFFFF12)), hairline)),
                None,
            ),
        };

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
            .when(!is_maximized && !window.is_fullscreen(), |shell| {
                shell.child(continuous_layer(
                    corner_spec,
                    None,
                    outer_stroke,
                    inner_specular,
                ))
            })
    }
}

#[cfg(test)]
mod interaction_tests;
