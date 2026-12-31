//! Headless interaction tests for the real Focus Desk confirmation sheet.
use super::*;
use gpui::{
    KeyDownEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, WindowingRequest,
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
    let modifiers = Default::default();
    let button = MouseButton::Left;
    window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers }), cx);
    window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
    redraw(window, cx);
    window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
    redraw(window, cx);
}

#[test]
#[ignore = "Requires GPUI's Linux headless platform and installed fonts"]
fn headless_delete_confirmation() {
    let completed = std::rc::Rc::new(std::cell::Cell::new(false));
    let success = completed.clone();
    gpui_kit::application()
        .with_windowing(WindowingRequest::Headless)
        .run(move |cx| {
            ui_kit::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.0), px(0.0)),
                    size(px(960.0), px(620.0)),
                ))),
                ..Default::default()
            };
            let opened = gpui_kit::open_window(options, cx, |w, cx| {
                cx.new(|cx| DemoApp::new(w, cx))
            });
            cx.spawn(async move |cx| {
                let (window, view) = opened.await.unwrap();
                let (initial, target) = window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    view.update(cx, |v, cx| {
                        v.add_task("长标题 / Long CJK and English ".repeat(12),
                            vec!["完整备注 / Full detail 日本語 한글 English."; 100].join("\n"),
                            FinderTagColor::Blue, cx);
                        v.toast = None;
                    });
                    redraw(w, cx);
                    let record = &view.read(cx).tasks[0];
                    assert_eq!(record.note.lines().count(), 100, "original paragraph breaks remain intact");
                    assert_eq!(task_preview(record.note.as_ref()).lines().count(), 1);
                    assert!(view.read(cx).list_scroll.max_offset().y < px(100.0),
                        "multiline notes must not inflate the list row");
                    let inspector = view.read(cx).inspector_scroll.clone();
                    assert!(inspector.max_offset().y > px(200.0), "long detail requires a real vertical scroll range");
                    assert!(inspector.bounds().bottom() < w.viewport_size().height - px(25.0),
                        "detail viewport must leave room for fixed footer");
                    inspector.set_offset(point(px(0.0), -inspector.max_offset().y));
                    redraw(w, cx);
                    assert!(inspector.offset().y < px(-200.0));
                    let initial = view.read(cx).tasks.len();
                    let target = view.read(cx).selected_task_id.expect("selected long task");
                    let vp = w.viewport_size();
                    click(
                        f32::from(vp.width) - 145.0,
                        f32::from(vp.height) - 45.0,
                        w,
                        cx,
                    );
                    assert!(view.read(cx).delete_modal_handle.is_open(), "fixed footer remains clickable after scrolling");
                    assert_eq!(view.read(cx).pending_delete_id, Some(target));
                    press("escape", w, cx);
                    assert_eq!(view.read(cx).tasks.len(), initial);
                    assert!(!view.read(cx).delete_modal_handle.is_open());
                    view.update(cx, |v, cx| v.confirm_delete(w, cx));
                    assert_eq!(view.read(cx).tasks.len(), initial);

                    view.update(cx, |v, cx| v.request_delete(target, w, cx));
                    redraw(w, cx);
                    assert!(view.read(cx).delete_modal_handle.is_open());
                    assert_eq!(view.read(cx).tasks.len(), initial);
                    assert!(view.read(cx).delete_cancel_focus.is_focused(w));

                    // Enter begins at Cancel. Dialog routing can defer the
                    // callback until the dispatch frame finishes.
                    press("enter", w, cx);
                    (initial, target)
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert!(!view.read(cx).delete_modal_handle.is_open());
                    assert_eq!(view.read(cx).tasks.len(), initial);

                    view.update(cx, |v, cx| v.request_delete(target, w, cx));
                    redraw(w, cx);
                    press("escape", w, cx);
                    assert!(!view.read(cx).delete_modal_handle.is_open());
                    assert_eq!(view.read(cx).tasks.len(), initial);

                    // The ID belongs to the original request, not a later selection.
                    view.update(cx, |v, cx| {
                        v.request_delete(target, w, cx);
                        v.selected_task_id = v.tasks.get(1).map(|t| t.id);
                        cx.notify();
                    });
                    redraw(w, cx);
                    assert!(view.read(cx).delete_cancel_focus.is_focused(w));
                    press("shift-tab", w, cx);
                    assert!(view.read(cx).delete_confirm_focus.is_focused(w), "Shift+Tab from Cancel wraps to Delete");
                    press("shift-tab", w, cx);
                    assert!(view.read(cx).delete_cancel_focus.is_focused(w), "Shift+Tab from Delete returns to Cancel");
                    press("tab", w, cx);
                    assert!(view.read(cx).delete_confirm_focus.is_focused(w), "Tab reaches the explicit delete button");
                    press("tab", w, cx);
                    assert!(view.read(cx).delete_cancel_focus.is_focused(w), "Tab wraps to Cancel");
                    assert_eq!(view.read(cx).tasks.len(), initial, "moving focus cannot delete");
                    press("tab", w, cx);
                    assert!(view.read(cx).delete_confirm_focus.is_focused(w));
                    press("enter", w, cx);
                }).unwrap();
                window.update(cx, |_, w, cx| {
                    redraw(w, cx);
                    assert!(!view.read(cx).delete_modal_handle.is_open());
                    assert_eq!(view.read(cx).tasks.len(), initial - 1);
                    assert!(!view.read(cx).tasks.iter().any(|task| task.id == target));
                }).unwrap();
                success.set(true);
                cx.update(|cx| cx.quit());
            }).detach();
        });
    assert!(completed.get(), "the dialog interaction assertions did not finish");
}
