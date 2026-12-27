//! Exercise real GPUI event dispatch without opening a desktop window.
use super::*;
use gpui::{
    Bounds, EntityInputHandler, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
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
            .child(TextField::new("text", &self.text, chosen_height(25)).clearable(true).disabled(self.disabled))
            .child(ComboBox::new("combo", &self.combo, vec!["one".into()], chosen_height(25)).disabled(self.disabled))
    }
}

struct MenuHarness {
    trigger_focus: FocusHandle,
    menu_focus: FocusHandle,
    invoked: Vec<u8>,
}
impl Render for MenuHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.menu_focus.clone();
        let owner = cx.entity().clone();
        div().size_full().child(
            Popover::new("keyboard-menu-pop")
                .menu_style()
                .track_focus(&focus)
                .trigger(Button::new("keyboard-menu-trigger", "Menu", chosen_height(25))
                    .track_focus(&self.trigger_focus))
                .content(move |_, _, cx| {
                    let popup = cx.entity().clone();
                    let first = owner.clone();
                    let last = owner.clone();
                    let never = owner.clone();
                    let p1 = popup.clone();
                    let p3 = popup.clone();
                    MenuList::new()
                        .keyboard_navigation("headless-menu-selection", &focus)
                        .item(MenuItem::new("one", "First").on_select(move |w, cx| {
                            first.update(cx, |v, _| v.invoked.push(1));
                            p1.update(cx, |p, cx| p.dismiss(w, cx));
                        }))
                        .item(MenuItem::new("two", "Disabled").disabled(true)
                            .on_select(move |_, cx| never.update(cx, |v, _| v.invoked.push(2))))
                        .separator()
                        .item(MenuItem::new("three", "Last").on_select(move |w, cx| {
                            last.update(cx, |v, _| v.invoked.push(3));
                            p3.update(cx, |p, cx| p.dismiss(w, cx));
                        }))
                }),
        )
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
            let menu = gpui_kit::open_window(options(), cx, |_, cx| {
                cx.new(|cx| MenuHarness {
                    trigger_focus: cx.focus_handle(),
                    menu_focus: cx.focus_handle(),
                    invoked: Vec::new(),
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
                        fields.update(cx, |s, cx| { s.disabled = false; cx.notify(); });
                        redraw(w, cx);
                        let input = fields.read(cx).text.clone();
                        click(50., 12., w, cx);
                        let empty_width = input.read(cx).input_bounds().size.width;
                        input.update(cx, |s, cx| {
                            // Actual native UTF-16 input-handler contract. Mark
                            // temporary text, replace it with committed CJK,
                            // and append surrogate-pair emoji.
                            s.replace_and_mark_text_in_range(None, "ni", Some(2..2), w, cx);
                            assert!(s.is_composing());
                            assert_eq!(s.marked_text_range(w, cx), Some(0..2));
                            s.replace_text_in_range(None, "你好", w, cx);
                            assert!(!s.is_composing());
                            s.replace_text_in_range(None, "日本語한글🙂", w, cx);
                        });
                        redraw(w, cx);
                        assert_eq!(input.read(cx).value(), "你好日本語한글🙂");
                        assert_eq!(input.read(cx).input_bounds().size.width, empty_width, "clear affordance must not move text");
                        // The reserved slot is directly to the right of the input.
                        let field = input.read(cx).input_bounds();
                        click(f32::from(field.right()) + 15.0, 12., w, cx);
                        assert!(input.read(cx).value().is_empty(), "clear button removes committed text");
                        assert!(input.read(cx).focus_handle(cx).is_focused(w), "clear returns focus to field");
                    })
                    .unwrap();

                let (window, menu) = menu.await.unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    // Focus the actual trigger, then open using GPUI keyboard dispatch.
                    let focus = menu.read(cx).trigger_focus.clone();
                    w.focus(&focus, cx);
                    redraw(w, cx);
                    press("enter", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert!(menu.read(cx).menu_focus.is_focused(w));
                    press("enter", w, cx);
                    assert!(menu.read(cx).invoked.is_empty(), "no implicit selection");
                    press("down", w, cx);
                    press("down", w, cx); // skip Disabled and separator
                    press("enter", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert_eq!(menu.read(cx).invoked, [3]);
                    assert!(menu.read(cx).trigger_focus.is_focused(w));
                    press("enter", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert!(menu.read(cx).menu_focus.is_focused(w));
                    press("enter", w, cx);
                    assert_eq!(menu.read(cx).invoked, [3], "reopening cannot activate a stale selection");
                    press("home", w, cx);
                    press("up", w, cx); // wrap to Last
                    press("down", w, cx); // wrap to First
                    press("space", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert_eq!(menu.read(cx).invoked, [3, 1]);
                    assert!(menu.read(cx).trigger_focus.is_focused(w));
                    press("enter", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    press("end", w, cx);
                    press("escape", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert_eq!(menu.read(cx).invoked, [3, 1]);
                    assert!(menu.read(cx).trigger_focus.is_focused(w));
                }).unwrap();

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
                        input.update(cx, |s, cx| {
                            s.replace_and_mark_text_in_range(None, "ceshi", Some(5..5), w, cx);
                            assert!(s.is_composing());
                        });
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
                        assert!(view.modal_handle.is_open(), "marked text Enter must not submit the modal");
                        assert_eq!(view.state.documents.len(), count);
                        let input = view.modal_input.clone();
                        input.update(cx, |s, cx| s.replace_text_in_range(None, "  测试文档  ", w, cx));
                        redraw(w, cx);
                        press("enter", w, cx);
                    }).unwrap();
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
