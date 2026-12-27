#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Production desktop application shell (`apps/desktop`).
//!
//! Demonstrates end-to-end 3-layer decoupling:
//! `app-core` (pure domain logic) + `ui-kit` / `ui-theme` (design system) + `ui-platform` (OS adapter).

use app_core::{AppCommand, AppState};
use gpui::{
    AppContext, BorrowAppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, WindowBounds, WindowOptions, div, px, size,
};
use ui_kit::{Button, ListItem, Sidebar, SidebarGroup, SidebarItem, Titlebar, WindowShell};
use ui_platform::{PlatformContext, WindowMaterial};
use ui_theme::{ActiveThemeExt, ControlHeight, ThemeState};

struct DesktopApp {
    state: AppState,
    _subscriptions: Vec<Subscription>,
}

impl DesktopApp {
    fn sync_material(window: &mut Window, cx: &mut gpui::App) {
        let is_dark = cx.theme_tokens().mode.is_dark();
        let is_active = cx.theme_tokens().activity.is_active();
        let platform = PlatformContext::global(cx);
        let resolution =
            platform.apply_window_material(window, WindowMaterial::Opaque, is_dark, is_active);
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.set_backdrop_translucent(resolution.translucent_active, cx);
        });
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = window.appearance();
        let active = window.is_window_active();
        cx.update_global::<ThemeState, _>(|theme, cx| {
            theme.sync_system_appearance(appearance, cx);
            theme.set_window_active(active, cx);
        });
        Self::sync_material(window, cx);

        let sub_activation = cx.observe_window_activation(window, |_this, window, cx| {
            let active = window.is_window_active();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.set_window_active(active, cx);
            });
            Self::sync_material(window, cx);
            cx.notify();
        });

        let sub_appearance = cx.observe_window_appearance(window, |_this, window, cx| {
            let appearance = window.appearance();
            cx.update_global::<ThemeState, _>(|theme, cx| {
                theme.sync_system_appearance(appearance, cx);
            });
            Self::sync_material(window, cx);
            cx.notify();
        });

        let sub_display = cx.observe_window_display(window, |_this, _window, cx| {
            cx.notify();
        });

        Self {
            state: AppState::default(),
            _subscriptions: vec![sub_activation, sub_appearance, sub_display],
        }
    }
}

impl Render for DesktopApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let selected = self.state.selected_document_id;

        WindowShell::new()
            .titlebar(
                Titlebar::new()
                    .title("Desktop App Skeleton")
                    .trailing_child(
                        Button::new("desktop-add", "+ 新建", chosen_height(20))
                            .primary()
                            .on_click(move |_, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.state.dispatch(AppCommand::CreateDocument {
                                        title: "新业务条目".into(),
                                        tag: "Core".into(),
                                    });
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .sidebar(
                Sidebar::new().child(
                    SidebarGroup::new("WORKSPACE").child(
                        SidebarItem::new("ws-all", "全部项目")
                            .badge(format!("{}", self.state.documents.len()))
                            .selected(true),
                    ),
                ),
            )
            .content(
                div()
                    .size_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(self.state.documents.iter().map(|doc| {
                        let id = doc.id;
                        let e = cx.entity().clone();
                        ListItem::new(format!("desk-doc-{}", id), doc.title.clone())
                            .subtitle(doc.subtitle.clone())
                            .badge(doc.badge.clone())
                            .selected(selected == Some(id))
                            .on_click(move |_, _, cx| {
                                e.update(cx, |this, cx| {
                                    this.state.dispatch(AppCommand::SelectDocument(id));
                                    cx.notify();
                                });
                            })
                    })),
            )
    }
}

fn chosen_height(px:u32)->ControlHeight { ControlHeight::new(px).expect("application-supplied height") }

fn main() {
    gpui_kit::application().run(|cx| {
        ui_kit::init(cx);
        let platform = PlatformContext::global(cx);
        let bounds = Bounds::centered(None, size(px(980.0), px(640.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(platform.titlebar_options(Some("Desktop App"))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| DesktopApp::new(window, cx))
        })
        .detach();
    });
}
