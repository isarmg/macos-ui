//! Headless interaction tests for the real Focus Desk confirmation sheet.
use super::*;
use gpui::{KeyDownEvent, Keystroke, PlatformInput, WindowingRequest};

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
                    size(px(1080.0), px(690.0)),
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
                    let initial = view.read(cx).tasks.len();
                    let target = view.read(cx).tasks[0].id;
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
