//! Gallery application root view: wires `app-core`, `ui-platform`, `ui-theme`, and `ui-kit`.

use app_core::{
    AppCommand, AppState, AppearancePreference, BackdropPreference, SidebarSection,
};
use gpui::{
    App, AppContext, BorrowAppContext, Context, Entity, FocusHandle, Focusable, FontWeight, Hsla,
    InteractiveElement, IntoElement, KeyBinding, KeyBindingContextPredicate, ParentElement, Render,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px, rgba,
};
use gpui_base::input::InputState;
use ui_kit::surface::{continuous_layer, curvature_comb_preview, glass_platter, l1_card, l2_elevated_panel};
use ui_kit::{
    Badge, Button, ButtonVariant, CapacityBar, Checkbox, CheckboxState, ColorWell, ComboBox,
    Disclosure, FinderTagColor, ListItem, MenuItem, MenuList, Modal, ModalHandle, PathBar,
    PopUpButton, PopUpOption, Popover, PopoverAnchor, ProgressBar, Radio, RatingControl,
    SegmentItem, SegmentedControl, Separator, Sidebar, SidebarGroup, SidebarItem, SidebarStyle,
    Slider, Spinner, SplitPane, Stepper, StorageBar, StorageSegment, Switch, TabBar, TabBarItem,
    TableColumn, TableView, TagDot, TextField, Titlebar, ToastBanner, TokenField,
    WindowControlsStyle, WindowShell,
};
use ui_platform::{
    AppMenuModel, LogicalShortcut, MenuCommand, MenuHostMode, MenuNode, PlatformContext,
    WindowMaterial,
};
use ui_theme::{
    AccentColor, ActiveThemeExt, AppearanceMode, ContinuousCornerSpec, ControlSize, CornerCurve,
    GlassClarity, PhysicalPixelGrid, TextScale, ThemeState,
};

mod file_table;
use file_table::FileTable;

const PRIMARY_DEMO: LogicalShortcut = LogicalShortcut::primary("s");

pub struct GalleryApp {
    state: AppState,
    focus: FocusHandle,
    search_input: Entity<InputState>,
    ime_input: Entity<InputState>,
    combo_input: Entity<InputState>,
    modal_input: Entity<InputState>,
    modal_handle: ModalHandle,
    app_menu_focus: FocusHandle,
    demo_menu_focus: FocusHandle,
    list_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    segmented_demo_value: SharedString,
    density_demo: ControlSize,
    controls_style: WindowControlsStyle,
    sidebar_style: SidebarStyle,
    switch_auto_frost: bool,
    switch_haptics: bool,
    checkbox_hairline: CheckboxState,
    checkbox_mixed: CheckboxState,
    radio_tab_mode: usize,
    stepper_radius: u32,
    popup_scale: SharedString,
    disclosure_open: bool,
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
    show_toast: bool,
    last_action_log: SharedString,
    backdrop_translucent: bool,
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

        // Sync initial appearance, activation, and Win11 DWM backdrop material.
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

        let backdrop_translucent = Self::apply_backdrop(
            state.preferences.backdrop,
            window,
            cx,
        );

        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("搜索组件或文档… (Search)")
        });
        let ime_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("在此测试中文 IME 输入法候选框位置与英中混排…")
                .default_value("Apple HIG 精致桌面控件 · 125%/150% DPI 清晰渲染")
        });
        let combo_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入或选择字体栈…")
                .default_value("Open Sans / Noto Sans CJK SC")
        });
        let modal_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("输入新条目名称…")
        });

        // Observe OS appearance changes, real window activation (Inactive state), and monitor DPI changes.
        let sub_activation = cx.observe_window_activation(window, |this, window, cx| {
            let active = window.is_window_active();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.set_window_active(active, cx);
            });
            this.backdrop_translucent = Self::apply_backdrop(
                this.state.preferences.backdrop,
                window,
                cx,
            );
            cx.notify();
        });

        let sub_appearance = cx.observe_window_appearance(window, |this, window, cx| {
            let appearance = window.appearance();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.sync_system_appearance(appearance, cx);
            });
            this.backdrop_translucent = Self::apply_backdrop(
                this.state.preferences.backdrop,
                window,
                cx,
            );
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

        Self {
            state,
            focus,
            search_input,
            ime_input,
            combo_input,
            modal_input,
            modal_handle: ModalHandle::new(false),
            app_menu_focus: cx.focus_handle(),
            demo_menu_focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            segmented_demo_value: "mica".into(),
            density_demo: ControlSize::Sm,
            controls_style: WindowControlsStyle::MacosTrafficLights,
            sidebar_style: SidebarStyle::EdgeToEdge,
            switch_auto_frost: true,
            switch_haptics: true,
            checkbox_hairline: CheckboxState::Checked,
            checkbox_mixed: CheckboxState::Indeterminate,
            radio_tab_mode: 0,
            stepper_radius: 26,
            popup_scale: "125%".into(),
            disclosure_open: true,
            well_color: Hsla::from(rgba(0x007AFFFF)),
            well_hex: "#007AFF".into(),
            token_chips: vec!["macOS 27".into(), "Liquid Glass".into(), "G⁴ 1.529R".into()],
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
            table: FileTable::default(),
            show_toast: true,
            last_action_log: "统一视觉已就绪：体验悬浮侧边栏、胶囊控件与磨砂度".into(),
            backdrop_translucent,
            _subscriptions: vec![sub_activation, sub_appearance, sub_display, sub_search],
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

    fn apply_backdrop(
        pref: BackdropPreference,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let material = match pref {
            BackdropPreference::Mica => WindowMaterial::MicaOrVibrancy,
            BackdropPreference::MicaAlt => WindowMaterial::MicaAltOrSidebar,
            BackdropPreference::Acrylic => WindowMaterial::AcrylicOrTransient,
            BackdropPreference::Opaque => WindowMaterial::Opaque,
        };
        let is_dark = cx.theme_tokens().mode.is_dark();
        let is_active = cx.theme_tokens().activity.is_active();
        let platform = PlatformContext::global(cx);
        let resolution = platform.apply_window_material(window, material, is_dark, is_active);

        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_backdrop_translucent(resolution.translucent_active, cx);
        });
        resolution.translucent_active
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
        self.backdrop_translucent = Self::apply_backdrop(self.state.preferences.backdrop, window, cx);
        self.last_action_log = format!("外观切换为 {:?}", pref).into();
        cx.notify();
    }

    fn set_backdrop(
        &mut self,
        pref: BackdropPreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.dispatch(AppCommand::SetBackdrop(pref));
        self.backdrop_translucent = Self::apply_backdrop(pref, window, cx);
        self.last_action_log = format!(
            "窗口底板材质切换为 {:?}（实际半透明透出: {}）",
            pref, self.backdrop_translucent
        )
        .into();
        cx.notify();
    }

    fn toggle_simulated_inactive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.dispatch(AppCommand::ToggleSimulatedInactive);
        let sim = self.state.preferences.simulate_inactive;
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_simulated_inactive(sim, cx);
        });
        self.backdrop_translucent = Self::apply_backdrop(self.state.preferences.backdrop, window, cx);
        self.last_action_log = if sim {
            "已锁定模拟失焦态 (Inactive) — 观察标题栏降权、主按钮与选中蓝退化为中性灰".into()
        } else {
            "已恢复跟随真实窗口激活态 (Active/Inactive)".into()
        };
        cx.notify();
    }

    fn render_titlebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let platform = PlatformContext::global(cx);
        let grid = PhysicalPixelGrid::from_window(window);
        let show_in_window_menu = platform.menu_host_mode() == MenuHostMode::InWindowTrigger;
        let sim_inactive = self.state.preferences.simulate_inactive;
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

        let mut tb = Titlebar::new()
            .title("macOS HIG Gallery")
            .controls_style(self.controls_style);

        if show_in_window_menu {
            let menu_focus = self.app_menu_focus.clone();
            tb = tb.leading_child(
                Popover::new("app-menu-popover")
                    .menu_style()
                    .track_focus(&menu_focus)
                    .anchor(PopoverAnchor::BottomLeft)
                    .trigger(
                        Button::new("app-menu-trigger", "☰")
                            .ghost()
                            .size(ControlSize::Xs),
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
                                        pop_entity.update(cx, |s, cx| s.dismiss(window, cx));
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
                                        pop_entity_sb.update(cx, |s, cx| s.dismiss(window, cx));
                                        e2.update(cx, |this, cx| this.toggle_sidebar(window, cx));
                                    }),
                            )
                    }),
            );
        }

        tb = tb
            .leading_child(
                Button::new("tb-toggle-sidebar", if self.state.preferences.sidebar_visible { "◧" } else { "▢" })
                    .ghost()
                    .size(ControlSize::Xs)
                    .on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| this.toggle_sidebar(window, cx));
                    }),
            )
            .center_child(
                SegmentedControl::new(
                    "tb-appearance-seg",
                    [
                        SegmentItem::new("system", "跟随系统"),
                        SegmentItem::new("light", "浅色"),
                        SegmentItem::new("dark", "深色"),
                    ],
                    current_appearance,
                )
                .size(ControlSize::Xs)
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
            .trailing_child(
                Button::new(
                    "tb-sim-inactive",
                    if sim_inactive { "失焦态: 模拟中" } else { "模拟失焦态" },
                )
                .variant(if sim_inactive {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ControlSize::Xs)
                .on_click(move |_, window, cx| {
                    entity_inactive.update(cx, |this, cx| {
                        this.toggle_simulated_inactive(window, cx);
                    });
                }),
            )
            .trailing_child({
                let dpi_tokens = cx.theme_tokens();
                div()
                    .relative()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(dpi_tokens.radius.badge)
                    .font(platform.font_stack().mono_font())
                    .text_size(dpi_tokens.typography.footnote)
                    .text_color(dpi_tokens.text.secondary)
                    .child(continuous_layer(
                        dpi_tokens.corner(dpi_tokens.radius.badge),
                        Some(dpi_tokens.control.track_well),
                        None,
                        None,
                    ))
                    .child(div().relative().child(format!("{}% DPI", grid.scale_percent())))
            });

        tb
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_section = self.state.active_section;
        let platform = PlatformContext::global(cx);
        let tokens = cx.theme_tokens();

        let mut nav_group = SidebarGroup::new("COMPONENT GALLERY");
        for section in SidebarSection::ALL {
            let section = *section;
            let entity = cx.entity().clone();
            nav_group = nav_group.child(
                SidebarItem::new(format!("nav-{:?}", section), section.title())
                    .selected(active_section == section)
                    .on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| {
                            window.focus(&this.focus, cx);
                            this.state.dispatch(AppCommand::SelectSection(section));
                            cx.notify();
                        });
                    }),
            );
        }

        let current_backdrop = match self.state.preferences.backdrop {
            BackdropPreference::Mica => "mica",
            BackdropPreference::MicaAlt => "mica-alt",
            BackdropPreference::Acrylic => "acrylic",
            BackdropPreference::Opaque => "opaque",
        };
        let entity_backdrop = cx.entity().clone();

        let current_curve = match tokens.corner_curve {
            CornerCurve::Circular => "circular",
            CornerCurve::AppleHardwareG4 => "hw-g4",
            _ => "apple-ui",
        };
        let entity_curve = cx.entity().clone();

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

        let current_chrome = match self.controls_style {
            WindowControlsStyle::MacosTrafficLights => "macos",
            WindowControlsStyle::Windows11 => "win11",
            WindowControlsStyle::PlatformDefault => "auto",
        };
        let entity_chrome = cx.entity().clone();

        let entity_sb_style = cx.entity().clone();
        let is_floating_sb = matches!(self.sidebar_style, SidebarStyle::Floating);

        let current_text_scale = match tokens.typography.scale {
            TextScale::Compact => "compact",
            TextScale::Standard => "standard",
            TextScale::Comfortable => "comfortable",
            TextScale::Large => "large",
        };
        let entity_text_scale = cx.entity().clone();
        let current_accent = tokens.accent_color;
        let accent_swatches_row = {
            let mut row = div().px(px(6.0)).pt(px(4.0)).flex().flex_row().items_center().gap(px(7.0));
            for &acc in AccentColor::ALL {
                let col = ui_theme::accent_swatch(acc, tokens.mode);
                let selected = acc == current_accent;
                let e_acc = cx.entity().clone();
                row = row.child(
                    div()
                        .id(format!("sb-accent-{:?}", acc))
                        .w(px(14.0))
                        .h(px(14.0))
                        .rounded(px(999.0))
                        .bg(col)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected, |d| {
                            d.child(div().w(px(5.0)).h(px(5.0)).rounded(px(999.0)).bg(gpui::white()))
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
            row
        };

        Sidebar::new()
            .style(self.sidebar_style)
            .width(px(236.0))
            .header(
                TextField::new("sidebar-search", &self.search_input)
                    .search()
                    .clear_accessibility_label("清除搜索")
                    .size(ControlSize::Sm)
                    .accessibility_label("搜索文档"),
            )
            .child(nav_group)
            .child(
                SidebarGroup::new("MACOS 27 LIQUID GLASS")
                    .child(
                        div()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .child(
                                SegmentedControl::new(
                                    "sidebar-clarity-seg",
                                    [
                                        SegmentItem::new("clear", "Clear").disabled(reduce_transparency),
                                        SegmentItem::new("balanced", "Balanced").disabled(reduce_transparency),
                                        SegmentItem::new("tinted", "Tinted").disabled(reduce_transparency),
                                    ],
                                    current_clarity,
                                )
                                .size(ControlSize::Xs)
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
                                        this.last_action_log =
                                            format!("Liquid Glass 通透模式: {}", clarity.label()).into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    )
                    .child(
                        div()
                            .px(px(6.0))
                            .pt(px(6.0))
                            .child(
                                Slider::new("sidebar-frost-slider", current_frost)
                                    .label("玻璃不透明度 (Clear ↔ Tinted)")
                                    .readout(format!("{}%", (current_frost * 100.0).round() as u32))
                                    .disabled(reduce_transparency)
                                    .on_change(move |val, _, cx| {
                                        entity_frost.update(cx, |this, cx| {
                                            cx.update_global::<ThemeState, _>(|theme, cx| {
                                                theme.set_glass_frost(val, cx);
                                            });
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
                        div()
                            .px(px(6.0))
                            .pt(px(4.0))
                            .child(
                                Switch::new("sidebar-floating-mode", is_floating_sb)
                                    .compact(true)
                                    .label("悬浮侧栏 (Floating)")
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
                        div()
                            .px(px(6.0))
                            .pt(px(4.0))
                            .child(
                                Switch::new("sidebar-reduce-transparency", reduce_transparency)
                                    .compact(true)
                                    .label("降低透明度 (Reduce)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_reduce_tr.update(cx, |this, cx| {
                                            cx.update_global::<ThemeState, _>(|theme, cx| {
                                                theme.set_reduce_transparency(checked, cx);
                                            });
                                            this.last_action_log = if checked {
                                                "已开启「降低透明度」：全部玻璃切换为高对比实色"
                                            } else {
                                                "已关闭「降低透明度」：恢复 Liquid Glass 折射"
                                            }
                                            .into();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(accent_swatches_row),
            )
            .child(
                SidebarGroup::new("APPLE DYNAMIC TYPE")
                    .child(
                        div()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .child(
                                SegmentedControl::new(
                                    "sidebar-text-scale-seg",
                                    [
                                        SegmentItem::new("compact", "92%"),
                                        SegmentItem::new("standard", "100%"),
                                        SegmentItem::new("comfortable", "108%"),
                                        SegmentItem::new("large", "116%"),
                                    ],
                                    current_text_scale,
                                )
                                .size(ControlSize::Xs)
                                .on_change(move |val, _, cx| {
                                    let scale = match val.as_ref() {
                                        "compact" => TextScale::Compact,
                                        "comfortable" => TextScale::Comfortable,
                                        "large" => TextScale::Large,
                                        _ => TextScale::Standard,
                                    };
                                    entity_text_scale.update(cx, |this, cx| {
                                        cx.update_global::<ThemeState, _>(|theme, cx| {
                                            theme.set_text_scale(scale, cx);
                                        });
                                        this.last_action_log =
                                            format!("Apple Dynamic Type: {}", scale.label()).into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    ),
            )
            .child(
                SidebarGroup::new("WINDOW CONTROLS")
                    .child(
                        div()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .child(
                                SegmentedControl::new(
                                    "sidebar-chrome-seg",
                                    [
                                        SegmentItem::new("macos", "macOS 红绿灯"),
                                        SegmentItem::new("win11", "Win11 控制区"),
                                    ],
                                    current_chrome,
                                )
                                .size(ControlSize::Xs)
                                .on_change(move |val, _, cx| {
                                    let style = match val.as_ref() {
                                        "win11" => WindowControlsStyle::Windows11,
                                        _ => WindowControlsStyle::MacosTrafficLights,
                                    };
                                    entity_chrome.update(cx, |this, cx| {
                                        this.controls_style = style;
                                        this.last_action_log = format!(
                                            "窗口控制区切换为: {}",
                                            if style == WindowControlsStyle::MacosTrafficLights {
                                                "macOS 左上红绿灯"
                                            } else {
                                                "Win11 右上角控制区"
                                            }
                                        )
                                        .into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    ),
            )
            .child(
                SidebarGroup::new("CORNER CURVE (APPLE G⁴)")
                    .child(
                        div()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .child(
                                SegmentedControl::new(
                                    "sidebar-curve-seg",
                                    [
                                        SegmentItem::new("apple-ui", "Apple UI"),
                                        SegmentItem::new("hw-g4", "Mac G⁴"),
                                        SegmentItem::new("circular", "普通 G¹"),
                                    ],
                                    current_curve,
                                )
                                .size(ControlSize::Xs)
                                .on_change(move |val, _, cx| {
                                    let curve = match val.as_ref() {
                                        "hw-g4" => CornerCurve::AppleHardwareG4,
                                        "circular" => CornerCurve::Circular,
                                        _ => CornerCurve::AppleUi,
                                    };
                                    entity_curve.update(cx, |this, cx| {
                                        cx.update_global::<ThemeState, _>(|theme, cx| {
                                            theme.set_corner_curve(curve, cx);
                                        });
                                        this.last_action_log =
                                            format!("全局圆角曲线切换为: {}", curve.label()).into();
                                        cx.notify();
                                    });
                                }),
                            ),
                    ),
            )
            .child(
                SidebarGroup::new("WINDOW BACKDROP (L0)")
                    .child(
                        div()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .child(
                                SegmentedControl::new(
                                    "sidebar-backdrop-seg",
                                    [
                                        SegmentItem::new("mica", "Mica"),
                                        SegmentItem::new("mica-alt", "Alt"),
                                        SegmentItem::new("acrylic", "Acrylic"),
                                        SegmentItem::new("opaque", "实色"),
                                    ],
                                    current_backdrop,
                                )
                                .size(ControlSize::Xs)
                                .on_change(move |val, window, cx| {
                                    let pref = match val.as_ref() {
                                        "mica-alt" => BackdropPreference::MicaAlt,
                                        "acrylic" => BackdropPreference::Acrylic,
                                        "opaque" => BackdropPreference::Opaque,
                                        _ => BackdropPreference::Mica,
                                    };
                                    entity_backdrop.update(cx, |this, cx| {
                                        this.set_backdrop(pref, window, cx);
                                    });
                                }),
                            ),
                    ),
            )
            .footer(
                div()
                    .pt(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(Separator::horizontal())
                    .child(
                        div()
                            .pt(px(4.0))
                            .px(px(6.0))
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!("Backend: {}", platform.display_name())),
                    )
                    .child(
                        div()
                            .px(px(6.0))
                            .text_size(tokens.typography.caption)
                            .text_color(tokens.text.tertiary)
                            .child(format!(
                                "状态: {:?} / {:?}",
                                tokens.mode, tokens.activity
                            )),
                    ),
            )
    }

    fn render_main_content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let section = self.state.active_section;

        div()
            .id("gallery-main-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.content_scroll)
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(20.0))
            // Section header + live status readout
            .child(
                div()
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
            .child(Separator::horizontal())
            // Section body
            .child(match section {
                SidebarSection::Overview => self.render_overview_section(window, cx).into_any_element(),
                SidebarSection::Controls => self.render_controls_section(window, cx).into_any_element(),
                SidebarSection::InputsAndIme => self.render_inputs_section(window, cx).into_any_element(),
                SidebarSection::ListsAndScroll => self.render_lists_section(window, cx).into_any_element(),
                SidebarSection::Overlays => self.render_overlays_section(window, cx).into_any_element(),
                SidebarSection::DpiAndHairline => self.render_dpi_section(window, cx).into_any_element(),
            })
    }

    fn render_overview_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);

        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(20.0))
            // 3-tier surface showcase (L0 / L1 / L2)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .min_w_0()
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
                                    .child("统一渐变与原生可选材质，安静地承载工具栏和侧栏。"),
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
                        div().flex_1().min_w_0().child(l2_elevated_panel(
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
                        ).h_full()),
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
        let density_key = match self.density_demo {
            ControlSize::Xs => "xs",
            ControlSize::Sm => "sm",
            ControlSize::Md => "md",
            ControlSize::Xl => "xl",
        };
        let active_size = self.density_demo;
        let platform = PlatformContext::global(cx);
        let save_hint = platform.format_display_shortcut(&PRIMARY_DEMO);

        l1_card(&tokens, grid)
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
                                SegmentItem::new("xs", "20pt"),
                                SegmentItem::new("sm", "24pt"),
                                SegmentItem::new("md", "28pt"),
                                SegmentItem::new("xl", "36pt"),
                            ],
                            density_key,
                        )
                        .size(ControlSize::Xs)
                        .on_change(move |val, _, cx| {
                            entity_density.update(cx, |this, cx| {
                                this.density_demo = match val.as_ref() {
                                    "xs" => ControlSize::Xs,
                                    "md" => ControlSize::Md,
                                    "xl" => ControlSize::Xl,
                                    _ => ControlSize::Sm,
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
                        Button::new("btn-primary-demo", "主要操作")
                            .primary()
                            .size(active_size)
                            .shortcut_hint(save_hint)
                            .on_click(move |_, _, cx| {
                                entity_btn.update(cx, |this, cx| this.activate_primary(cx));
                            }),
                    )
                    .child(
                        Button::new("btn-secondary-demo", "次级操作")
                            .secondary()
                            .size(active_size),
                    )
                    .child(
                        Button::new("btn-tinted-demo", "强调")
                            .tinted()
                            .size(active_size),
                    )
                    .child(
                        Button::new("btn-ghost-demo", "轻按钮")
                            .ghost()
                            .size(active_size),
                    )
                    .child(
                        Button::new("btn-destructive-demo", "删除…")
                            .destructive_quiet()
                            .size(active_size),
                    )
                    .child(
                        Button::new("btn-confirm-danger-demo", "确认删除")
                            .destructive()
                            .size(active_size),
                    )
                    .child(
                        Button::new("btn-disabled-demo", "禁用")
                            .secondary()
                            .size(active_size)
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
                                Stepper::new("demo-stepper", format!("{} pt", step_val))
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
                            .child(Badge::new("macOS 27")),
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
                                    .label("自适应折射高光 (Switch)")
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
                                    .label("紧凑开关 (32×17pt)")
                                    .on_change(move |checked, _, _, cx| {
                                        entity_sw2.update(cx, |this, cx| {
                                            this.switch_haptics = checked;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w(px(220.0))
                            .child(
                                Slider::new("demo-glass-slider", frost_val)
                                    .disabled(tokens.reduce_transparency)
                                    .label("macOS 27 玻璃通透度 (支持连续拖拽)")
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
                                        ColorWell::new("demo-color-well", self.well_color)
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
                                    .child(Spinner::new().size(px(16.0)).animated("demo-spinner"))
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
                            .child(Badge::new("Neutral"))
                            .child(Badge::new("Accent").accent())
                            .child(Badge::new("Verified").success())
                            .child(Badge::new("125% DPI").warning())
                            .child(Badge::new("Destructive").destructive()),
                    )
                    .child(
                        Disclosure::new("demo-disclosure", "macOS 27 高级储存与刻度详情 (Disclosure)", self.disclosure_open)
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
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        glass_platter(&tokens, grid, px(28.0))
                            .child(Button::new("platter-back", "‹").ghost().size(ControlSize::Xs))
                            .child(Button::new("platter-fwd", "›").ghost().size(ControlSize::Xs))
                            .child(Button::new("platter-share", "分享").ghost().size(ControlSize::Xs)),
                    )
                    .child(
                        SegmentedControl::new(
                            "demo-segmented",
                            [
                                SegmentItem::new("mica", "Mica"),
                                SegmentItem::new("vibrancy", "Vibrancy"),
                                SegmentItem::new("acrylic", "Acrylic"),
                                SegmentItem::new("solid", "Solid"),
                            ],
                            self.segmented_demo_value.clone(),
                        )
                        .size(active_size)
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
                        TextField::new("ime-test-field", &self.ime_input)
                            .size(ControlSize::Md)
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
                                    TextField::new("demo-search-field", &self.search_input)
                                        .search()
                                        .clear_accessibility_label("清除搜索")
                                        .size(ControlSize::Sm)
                                        .accessibility_label("搜索框"),
                                ),
                            )
                            .child(
                                div().flex_1().child(
                                    ComboBox::new(
                                        "demo-combo-box",
                                        &self.combo_input,
                                        [
                                            "Open Sans / Noto Sans CJK SC".into(),
                                            "SF Pro Display / PingFang SC".into(),
                                            "SF Mono / PingFang SC".into(),
                                        ],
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
                    .child({
                        let e_tok = cx.entity().clone();
                        TokenField::new("demo-token-field", self.token_chips.clone())
                            .placeholder("点击标签右侧 × 可移除芯片")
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
                            .child(format!("共 {} 项（点击顶栏「模拟失焦态」验证蓝变灰）", docs.len())),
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
                        TabBar::new("demo-doc-tabs", self.doc_tabs.clone(), self.active_doc_tab.clone())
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
                            }),
                    )
                    .child(
                        div().h(px(164.0)).child(
                            SplitPane::new("demo-split-pane", self.split_pane_width)
                                .min_leading(px(180.0))
                                .max_leading(px(520.0))
                                .on_resize(move |w, _, cx| {
                                    e_split.update(cx, |this, cx| {
                                        this.split_pane_width = w;
                                        cx.notify();
                                    });
                                })
                                .leading(
                                    TableView::new(
                                        "demo-table-view",
                                        [
                                            TableColumn::flex("名称"),
                                            TableColumn::fixed("修改日期", px(96.0)),
                                            TableColumn::fixed("大小", px(68.0)).align_right(),
                                        ],
                                        rows.iter().map(|row| row.to_table_row()),
                                    )
                                    .selected_index(selected_index)
                                    .sort_column(self.table.column, self.table.ascending)
                                    .on_select(move |idx, _, cx| {
                                        e_tbl.update(cx, |this, cx| {
                                            this.table.selected = rows[idx].name;
                                            cx.notify();
                                        });
                                    })
                                    .on_sort(move |column, _, cx| {
                                        e_sort.update(cx, |this, cx| {
                                            this.table.sort_by(column);
                                            cx.notify();
                                        });
                                    }),
                                )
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
            .child(
                div()
                    .id("gallery-doc-list")
                    .h(px(320.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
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
                                    this.last_action_log = format!("选中列表项: {}", t).into();
                                    cx.notify();
                                });
                            })
                    })),
            )
    }

    fn render_overlays_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let modal_handle = self.modal_handle.clone();
        let entity_pop = cx.entity().clone();

        l1_card(&tokens, grid)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(tokens.typography.subheading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Popover, Modal & ToastBanner · L2 微高光悬浮层、锚定防溢出与焦点陷阱"),
            )
            .when(self.show_toast, |card| {
                let e_toast = cx.entity().clone();
                card.child(
                    div().max_w(px(360.0)).child(
                        ToastBanner::new(
                            "demo-toast-banner",
                            "GPUI macOS 27 Kit",
                            "已同步 Liquid Glass 控件库、G⁴ 连续圆角与 Win11 DWM Mica 材质。",
                        )
                        .on_dismiss(move |_, cx| {
                            e_toast.update(cx, |this, cx| {
                                this.show_toast = false;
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
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        Popover::new("demo-popover")
                            .anchor(PopoverAnchor::BottomLeft)
                            .trigger(
                                Button::new("demo-popover-btn", "打开 L2 Popover ▾")
                                    .secondary()
                                    .size(ControlSize::Sm),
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
                                            .child("复用 gpui-base 视口防溢出翻转、Esc 关闭与焦点恢复；视觉采用 1px 同心亮部内描边 + 双层柔影。"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .justify_end()
                                            .child(
                                                Button::new("pop-close-btn", "知道了")
                                                    .primary()
                                                    .size(ControlSize::Xs)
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
                                Button::new("demo-nsmenu-btn", "打开 macOS 27 菜单 ▾")
                                    .tinted()
                                    .size(ControlSize::Sm),
                            )
                            .content({
                                let e_menu = cx.entity().clone();
                                let menu_focus = self.demo_menu_focus.clone();
                                move |_, _, cx| {
                                    let pop_e = cx.entity().clone();
                                    let p1 = pop_e.clone();
                                    let p2 = pop_e.clone();
                                    let p3 = pop_e.clone();
                                    let e1 = e_menu.clone();
                                    let e2 = e_menu.clone();
                                    let e3 = e_menu.clone();
                                    MenuList::new()
                                        .keyboard_navigation("demo-menu-selection", &menu_focus)
                                        .min_width(px(210.0))
                                        .item(
                                            MenuItem::new("m-open", "打开文件")
                                                .checked(true)
                                                .shortcut("⌘O")
                                                .on_select(move |w, cx| {
                                                    p1.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e1.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 打开文件".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .item(
                                            MenuItem::new("m-copy", "复制路径")
                                                .shortcut("⌥⌘C")
                                                .on_select(move |w, cx| {
                                                    p2.update(cx, |s, cx| s.dismiss(w, cx));
                                                    e2.update(cx, |this, cx| {
                                                        this.last_action_log = "NSMenu: 复制路径".into();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .separator()
                                        .item(
                                            MenuItem::new("m-del", "移到废纸篓")
                                                .destructive()
                                                .shortcut("⌘⌫")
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
                        Button::new("demo-open-modal", "打开 Modal 模态框…")
                            .primary()
                            .size(ControlSize::Sm)
                            .on_click(move |_, window, cx| {
                                modal_handle.open(window, cx);
                            }),
                    ),
            )
    }

    fn render_dpi_section(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline_f32: f32 = grid.hairline().into();
        let hairline = grid.hairline();

        let render_curve_card = |title: &'static str,
                                 subtitle: &'static str,
                                 curve: CornerCurve| {
            let spec = ContinuousCornerSpec::new(px(34.0), curve);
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
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                l1_card(&tokens, grid)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(tokens.typography.subheading)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Apple 连续圆角对比（实时曲率梳 κ(s) + 法向等距内壳 C + t·N_in）"),
                    )
                    .child(
                        div()
                            .text_size(tokens.typography.body_sm)
                            .text_color(tokens.text.secondary)
                            .child("蓝色曲率梳直观展示切点连续性：普通圆角在直边接缝处曲率突变（阶跃硬边）；Apple UI G⁴（1.529R）与 Mac mini/Studio 纯 G⁴（1.824R）曲率从 0 平滑爬升且内层采用严格法向等距偏移，壁厚处处相等无月牙畸变。"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(14.0))
                            .child(render_curve_card(
                                "普通圆角 G¹ (α=1.0)",
                                "d = 1.000R · 切点曲率瞬间阶跃（对照组）",
                                CornerCurve::Circular,
                            ))
                            .child(render_curve_card(
                                "Apple UI G⁴ (α=0.349)",
                                "d = 1.529R · 对齐 CoreAnimation / Figma 60%",
                                CornerCurve::AppleUi,
                            ))
                            .child(render_curve_card(
                                "Mac 硬件纯 G⁴ (α=0.0)",
                                "d = 1.824R · Mac mini / Studio 45° 零圆弧拼接",
                                CornerCurve::AppleHardwareG4,
                            )),
                    ),
            )
            .child(
                l1_card(&tokens, grid)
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

    fn render_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel_handle = self.modal_handle.clone();
        let confirm_handle = self.modal_handle.clone();
        let keyboard_entity = cx.entity();
        let entity = cx.entity().clone();

        Modal::new("gallery-create-modal", self.modal_handle.clone(), "新建验收条目")
            .initial_focus(self.modal_input.read(cx).focus_handle(cx))
            .on_confirm(move |window, cx| {
                if keyboard_entity.read(cx).modal_input.read(cx).is_composing() {
                    return false;
                }
                keyboard_entity.update(cx, |this, cx| this.create_document(window, cx));
                true
            })
            .icon("✦")
            .description("本模态框基于 gpui-base::Dialog（内置焦点陷阱、Esc 关闭、遮罩点击关闭），采用 macOS 27 26pt G⁴ 同心液态玻璃（26pt − 12pt 边距 = 14pt 胶囊按钮）。")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        TextField::new("modal-doc-title", &self.modal_input)
                            .size(ControlSize::Md)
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
                        Button::new("modal-cancel", "取消")
                            .secondary()
                            .size(ControlSize::Md)
                            .on_click(move |_, window, cx| {
                                cancel_handle.close(window, cx);
                            }),
                    )
                    .child(
                        Button::new("modal-confirm", "创建条目")
                            .primary()
                            .size(ControlSize::Md)
                            .on_click(move |_, window, cx| {
                                entity.update(cx, |this, cx| this.create_document(window, cx));
                                confirm_handle.close(window, cx);
                            }),
                    ),
            )
    }
}

impl Render for GalleryApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut shell = WindowShell::new()
            .titlebar(self.render_titlebar(window, cx))
            .content(self.render_main_content(window, cx));

        if self.state.preferences.sidebar_visible {
            shell = shell.sidebar(self.render_sidebar(cx));
        }

        div()
            .size_full()
            .track_focus(&self.focus)
            .when(self.state.active_section == SidebarSection::Controls, |root| {
                root.key_context("GalleryControls")
            })
            .on_action(cx.listener(Self::handle_menu_command))
            .child(shell)
            .child(self.render_modal(cx))
    }
}

#[cfg(test)]
mod interaction_tests;
