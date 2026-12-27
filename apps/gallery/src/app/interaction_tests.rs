//! Exercise real GPUI event dispatch without opening a desktop window.
use super::*;
use gpui::{
    Bounds, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, WindowBounds, WindowOptions, WindowingRequest, point, size,
};

fn redraw(window: &mut Window, cx: &mut App) {
    window.refresh();
    window.draw(cx).clear(cx);
}

fn press(key: &'static str, window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: Keystroke::parse(key).unwrap(),
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
    redraw(window, cx);
}

fn click(x: f32, y: f32, window: &mut Window, cx: &mut App) {
    let position = point(px(x), px(y));
    let button = MouseButton::Left;
    let modifiers = Default::default();
    window.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button: None,
            modifiers,
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        }),
        cx,
    );
    redraw(window, cx);
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button,
            position,
            modifiers,
            click_count: 1,
        }),
        cx,
    );
    redraw(window, cx);
}

struct Fields {
    text: Entity<InputState>,
    combo: Entity<InputState>,
    disabled: bool,
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(TextField::new("text", &self.text).disabled(self.disabled))
            .child(ComboBox::new("combo", &self.combo, vec!["one".into()]).disabled(self.disabled))
    }
}

fn options() -> WindowOptions {
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(1160.), px(760.)));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..Default::default()
    }
}

#[test]
#[ignore = "Requires GPUI's Linux headless platform and installed fonts"]
fn headless_gallery() {
    let completed = std::rc::Rc::new(std::cell::Cell::new(false));
    let success = completed.clone();
    gpui_kit::application()
        .with_windowing(WindowingRequest::Headless)
        .run(move |cx| {
            ui_kit::init(cx);
            GalleryApp::install_menus(cx);
            let fields = gpui_kit::open_window(options(), cx, |w, cx| {
                let text = cx.new(|cx| InputState::new(w, cx));
                let combo = cx.new(|cx| InputState::new(w, cx));
                cx.new(|_| Fields {
                    text,
                    combo,
                    disabled: true,
                })
            });
            let gallery =
                gpui_kit::open_window(options(), cx, |w, cx| cx.new(|cx| GalleryApp::new(w, cx)));
            cx.spawn(async move |cx| {
                let (window, fields) = fields.await.unwrap();
                window
                    .update(cx, |_, w, cx| {
                        for disabled in [true, false, true] {
                            fields.update(cx, |s, cx| {
                                s.disabled = disabled;
                                cx.notify();
                            });
                            redraw(w, cx);
                            for (input, y) in [
                                (fields.read(cx).text.clone(), 12.),
                                (fields.read(cx).combo.clone(), 36.),
                            ] {
                                click(50., y, w, cx);
                                assert_eq!(input.read(cx).is_editable(), !disabled);
                                assert_eq!(
                                    input.read(cx).focus_handle(cx).is_focused(w),
                                    !disabled
                                );
                            }
                        }
                    })
                    .unwrap();

                let (window, gallery) = gallery.await.unwrap();
                let count = window
                    .update(cx, |_, w, cx| {
                        redraw(w, cx);
                        let count = gallery.read(cx).state.documents.len();
                        press("ctrl-b", w, cx);
                        assert!(!gallery.read(cx).state.preferences.sidebar_visible);
                        press("ctrl-n", w, cx);
                        let modal = gallery.read(cx).modal_handle.clone();
                        assert!(modal.is_open());
                        click(580., 380., w, cx);
                        assert!(modal.is_open(), "sheet press must not dismiss");
                        click(25., 45., w, cx);
                        assert!(!modal.is_open(), "backdrop press must dismiss");
                        press("ctrl-n", w, cx);
                        let input = gallery.read(cx).modal_input.clone();
                        assert!(input.read(cx).focus_handle(cx).is_focused(w));
                        input.update(cx, |s, cx| s.set_value("  测试文档  ", w, cx));
                        redraw(w, cx);
                        press("enter", w, cx);
                        count
                    })
                    .unwrap();
                // The dialog can defer unclaimed Enter until the event finishes.
                window
                    .update(cx, |_, w, cx| {
                        redraw(w, cx);
                        let view = gallery.read(cx);
                        assert!(!view.modal_handle.is_open());
                        assert_eq!(view.state.documents.len(), count + 1);
                        assert_eq!(view.state.documents[0].title, "测试文档");
                        assert!(view.modal_input.read(cx).value().is_empty());
                        press("ctrl-b", w, cx);
                        assert!(gallery.read(cx).state.preferences.sidebar_visible);
                        press("ctrl-n", w, cx);
                        let input = gallery.read(cx).modal_input.clone();
                        let field = input.read(cx).input_bounds();
                        // The confirm button sits below the right edge of the input.
                        click(field.center().x.into(), field.center().y.into(), w, cx);
                        assert!(gallery.read(cx).modal_handle.is_open());
                        click(
                            f32::from(field.right()) - 18.,
                            f32::from(field.center().y) + 42.,
                            w,
                            cx,
                        );
                        assert!(!gallery.read(cx).modal_handle.is_open());
                        assert_eq!(gallery.read(cx).state.documents.len(), count + 2);
                        assert_eq!(gallery.read(cx).state.documents[0].title, "未命名新建文档");
                        press("ctrl-b", w, cx);
                        assert!(!gallery.read(cx).state.preferences.sidebar_visible);
                        press("ctrl-,", w, cx);
                        assert!(gallery.read(cx).state.preferences.sidebar_visible);
                        press("ctrl-shift-i", w, cx);
                        assert!(gallery.read(cx).state.preferences.simulate_inactive);
                        let previous = gallery.read(cx).last_action_log.clone();
                        press("ctrl-s", w, cx);
                        assert_eq!(gallery.read(cx).last_action_log, previous);
                        gallery.update(cx, |view, cx| {
                            view.state
                                .dispatch(AppCommand::SelectSection(SidebarSection::Controls));
                            cx.notify();
                        });
                        redraw(w, cx);
                        press("ctrl-s", w, cx);
                        assert_eq!(
                            gallery.read(cx).last_action_log.as_ref(),
                            "触发 Primary 主按钮"
                        );
                        cx.update_global::<ThemeState, _>(|t, cx| {
                            t.set_reduce_transparency(true, cx);
                            t.set_glass_frost(0.2, cx);
                            t.set_glass_clarity(GlassClarity::Clear, cx);
                            assert!(t.tokens.reduce_transparency);
                            assert_eq!(t.tokens.glass_frost, 1.);
                            t.set_reduce_transparency(false, cx);
                            assert_eq!(t.tokens.glass_frost, GlassClarity::Clear.frost());
                        });
                    })
                    .unwrap();
                success.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(
        completed.get(),
        "the event loop exited before the assertions ran"
    );
}
