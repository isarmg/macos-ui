#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Production desktop application shell (`apps/desktop`).
//!
//! Shares the exact macOS 27 architecture used across `demo` and `gallery`:
//! - Embedded Apple fonts (`SF Pro` / `PingFang SC` / `SF Mono`)
//! - Transparent frameless pure Hardware G⁴ (`1.8243R`, `26pt`) outer window contour
//! - Concentric Floating Liquid Glass Sidebar (`236px`, `8px` pad) hosting macOS Traffic Lights
//! - Unified `52px` flat workspace toolbar with double-click `toggle_maximize` and `16px` hairline.

use app_core::{AppCommand, AppState, SidebarSection};
use gpui::{
    AppContext, BorrowAppContext, Bounds, Context, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled,
    Subscription, Window, WindowBounds, WindowOptions, div, prelude::FluentBuilder, px, size,
};
use ui_kit::surface::{concentric_liquid_glass_layer, continuous_layer, g4_corners_fill_layer};
use ui_kit::{
    Button, Icon, IconName, ListItem, OverlayScrollbar, SidebarGroup, SidebarItem, TrafficLights,
    drag_spacer, effective_window_outer_radius, outer_window_border_stroke,
    sync_window_custom_frame,
};
use ui_platform::PlatformContext;
use ui_theme::{ActiveThemeExt, AppearanceMode, ControlHeight, PhysicalPixelGrid, ThemeState};

include!(concat!(env!("OUT_DIR"), "/embedded_fonts.rs"));

fn chosen_height(px: u32) -> ControlHeight {
    ControlHeight::new(px).expect("application-supplied height")
}

struct DesktopApp {
    state: AppState,
    focus: FocusHandle,
    list_scroll: ScrollHandle,
    next_item_num: usize,
    _subscriptions: Vec<Subscription>,
}

impl DesktopApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = window.appearance();
        let active = window.is_window_active();
        let launch_appearance = AppearanceMode::from_launch_args(std::env::args());
        cx.update_global::<ThemeState, _>(|theme, cx| {
            if let Some(mode) = launch_appearance {
                theme.set_appearance(mode, false, cx);
            } else {
                theme.sync_system_appearance(appearance, cx);
            }
            theme.set_window_active(active, cx);
        });
        sync_window_custom_frame(window, cx);

        let focus = cx.focus_handle();
        window.focus(&focus, cx);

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

        let sub_theme = cx.observe_global::<ThemeState>(|_this, cx| {
            cx.notify();
        });

        Self {
            state: AppState::default(),
            focus,
            list_scroll: ScrollHandle::new(),
            next_item_num: 1,
            _subscriptions: vec![sub_activation, sub_appearance, sub_display, sub_theme],
        }
    }
}

impl Render for DesktopApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = cx.theme_tokens().clone();
        let grid = PhysicalPixelGrid::from_window(window);
        let hairline = grid.hairline();
        let platform = PlatformContext::global(cx);
        let fonts = platform.font_stack();
        let insets = platform.titlebar_insets(window.is_maximized(), window.is_fullscreen());
        let is_maximized = window.is_maximized();
        let outer_radius = effective_window_outer_radius(window, px(26.0), cx);
        let outer_spec = tokens.corner(outer_radius);

        let sb_pad = grid.snap(px(8.0));
        let sb_w = grid.snap(px(236.0));
        let outer_r_f32: f32 = outer_radius.into();
        let sb_pad_f32: f32 = sb_pad.into();
        let (sb_spec, sb_dilate, sb_r) =
            if !is_maximized && outer_r_f32 > sb_pad_f32 + 6.0 {
                (outer_spec.inset(sb_pad), sb_pad, px(outer_r_f32 - sb_pad_f32))
            } else {
                let r = px(14.0);
                (tokens.corner(r), px(0.0), r)
            };

        let entity = cx.entity().clone();
        let selected = self.state.selected_document_id;

        let sidebar = div()
            .relative()
            .size_full()
            .rounded(px(f32::from(sb_r) * 1.15))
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
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .w_full()
                    .h_full()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(52.0) - sb_pad)
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .when(!insets.render_custom_window_controls, |bar| {
                                bar.child(div().w(insets.leading).h_full().flex_shrink_0())
                            })
                            .when(insets.render_custom_window_controls, |bar| {
                                bar.child(
                                    div()
                                        .pl(grid.snap(px(6.0)))
                                        .h_full()
                                        .child(TrafficLights::new()),
                                )
                            })
                            .child(drag_spacer().flex_1()),
                    )
                    .child(
                        div()
                            .id("desktop-sidebar-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(10.0))
                            .pb(px(10.0))
                            .child({
                                let e_all = cx.entity().clone();
                                SidebarGroup::new("工作区").child(
                                    SidebarItem::new("ws-all", "全部项目")
                                        .leading_icon(
                                            Icon::new(IconName::Inbox)
                                                .size(px(14.0))
                                                .color(tokens.control.sidebar_selection_text),
                                        )
                                        .badge(format!("{}", self.state.documents.len()))
                                        .selected(true)
                                        .on_click(move |_, _, cx| {
                                            e_all.update(cx, |this, cx| {
                                                this.state.dispatch(AppCommand::SelectSection(
                                                    SidebarSection::Overview,
                                                ));
                                                cx.notify();
                                            });
                                        }),
                                )
                            }),
                    ),
            );

        let toolbar = div()
            .relative()
            .w_full()
            .h(px(52.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        drag_spacer()
                            .min_w_0()
                            .overflow_hidden()
                            .pl(px(18.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(tokens.text.primary)
                                    .child("工作台"),
                            ),
                    )
                    .child(drag_spacer().flex_1().min_w_0())
                    .child(
                        div().pr(px(16.0)).flex_shrink_0().child(
                            Button::new("desktop-add", "+ 新建", chosen_height(25))
                                .primary()
                                .on_click(move |_, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        let num = this.next_item_num;
                                        this.next_item_num += 1;
                                        this.state.dispatch(AppCommand::CreateDocument {
                                            title: format!("新业务条目 #{num}"),
                                            tag: "核心".into(),
                                        });
                                        cx.notify();
                                    });
                                }),
                        ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .px(px(16.0))
                    .child(div().w_full().h(hairline).bg(tokens.border.hairline)),
            );

        let outer_stroke = Some(outer_window_border_stroke(&tokens, hairline));

        div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .bg(gpui::transparent_black())
            .text_color(tokens.text.primary)
            .font(fonts.ui_font())
            .text_size(tokens.typography.body)
            .child(g4_corners_fill_layer(
                outer_spec,
                tokens.surface.l1_content,
                true,
                true,
                true,
                true,
            ))
            .child(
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
                            .child(toolbar)
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .child(
                                        div()
                                            .id("desktop-doc-list")
                                            .size_full()
                                            .overflow_y_scroll()
                                            .track_scroll(&self.list_scroll)
                                            .child(
                                                div()
                                                    .w_full()
                                                    .min_w_0()
                                                    .p(px(16.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .children(self.state.documents.iter().map(
                                                        |doc| {
                                                            let id = doc.id;
                                                            let e = cx.entity().clone();
                                                            ListItem::new(
                                                                format!("desk-doc-{}", id),
                                                                doc.title.clone(),
                                                            )
                                                            .subtitle(doc.subtitle.clone())
                                                            .badge(doc.badge.clone())
                                                            .selected(selected == Some(id))
                                                            .on_click(move |_, _, cx| {
                                                                e.update(cx, |this, cx| {
                                                                    this.state.dispatch(
                                                                        AppCommand::SelectDocument(
                                                                            id,
                                                                        ),
                                                                    );
                                                                    cx.notify();
                                                                });
                                                            })
                                                        },
                                                    )),
                                            ),
                                    )
                                    .child(OverlayScrollbar::vertical(&self.list_scroll)),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(sb_pad)
                            .left(sb_pad)
                            .bottom(sb_pad)
                            .w(sb_w)
                            .child(sidebar),
                    ),
            )
            .when(f32::from(outer_radius) > 0.0, |shell| {
                shell.child(continuous_layer(outer_spec, None, outer_stroke, None))
            })
    }
}

fn main() {
    gpui_kit::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(|cx| {
            ui_kit::init_with_fonts(cx, embedded_apple_fonts());
            let platform = PlatformContext::global(cx);
            let bounds = Bounds::centered(None, size(px(980.0), px(640.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(680.0), px(460.0))),
                titlebar: Some(platform.titlebar_options(Some("工作台"))),
                window_background: platform.preferred_window_background(),
                window_decorations: platform
                    .supports_client_rounded_frame()
                    .then_some(gpui::WindowDecorations::Client),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| DesktopApp::new(window, cx))
            })
            .detach();
            cx.activate(true);
        });
}
