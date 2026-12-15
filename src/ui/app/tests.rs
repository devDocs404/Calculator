use super::{Calc, Page, Root, minimum_window_size};
use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext, WindowHandle, px, size};

fn demo(cx: &mut TestAppContext) -> (WindowHandle<Root>, Entity<Calc>) {
    cx.update(gpui_component::init);
    let mut entity = None;
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| Calc::new(&["--demo".into()], None, window, cx));
        entity = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    (window, entity.unwrap())
}

#[gpui::test]
fn notes_edit_lines_and_switch_pages_without_committing(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    visual.simulate_keystrokes(&format!("{modifier}-4"));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let new_page = visual.debug_bounds("notes-new").unwrap();
    visual.simulate_click(new_page.center(), Default::default());
    visual.run_until_parked();
    visual.simulate_input("Budget");
    visual.simulate_keystrokes("enter");
    visual.simulate_input("500 usd to try");
    visual.simulate_keystrokes("enter 2 + 3 up");
    view.read_with(&visual, |app, cx| {
        assert_eq!(app.notebook.notes.active, 1);
        assert_eq!(app.notebook.notes.texts[1], "Budget\n500 usd to try\n2+3");
        assert_eq!(app.notes.input.read(cx).cursor_position().line, 1);
        assert_eq!(app.notebook.answer, "5040");
        assert_eq!(app.notebook.entries.len(), 4);
    });
    visual.simulate_keystrokes("down end 0");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let editor = visual.debug_bounds("notes-editor").unwrap();
    let answer = visual.debug_bounds("note-answer-1").unwrap();
    assert!(answer.left() >= editor.right());
    assert_eq!(answer.top(), editor.top() + answer.size.height);
    assert!(answer.right() <= minimum_window_size().width);
    let prev = visual.debug_bounds("notes-prev").unwrap();
    visual.simulate_click(prev.center(), Default::default());
    visual.run_until_parked();
    view.read_with(&visual, |app, cx| {
        assert_eq!(app.notebook.notes.active, 0);
        assert_eq!(
            app.notes.input.read(cx).value().as_ref(),
            app.notebook.notes.texts[0]
        );
        assert_eq!(app.notebook.notes.texts[1], "Budget\n500 usd to try\n2+30");
    });
}

#[gpui::test]
fn notes_restore_each_pages_caret_scroll_and_undo(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    let switch = |visual: &mut VisualTestContext, page| {
        visual.update(|w, cx| {
            view.update(cx, |app, cx| app.note_page(page, w, cx));
        });
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear());
    };
    visual.update(|w, cx| view.update(cx, |app, cx| app.open_page(Page::Notes, w, cx)));
    switch(&mut visual, 1);
    let long = format!("{}500 usd to try", "12+3\n".repeat(40));
    visual.simulate_input(&long);
    visual.simulate_keystrokes("left");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let last = visual.debug_bounds("note-answer-40").unwrap();
    assert!(last.bottom() < minimum_window_size().height);
    switch(&mut visual, 2);
    visual.simulate_input("Other page");
    switch(&mut visual, 1);
    view.read_with(&visual, |app, cx| {
        assert_eq!(app.notes.input.read(cx).cursor(), long.len() - 1);
    });
    assert_eq!(
        visual.debug_bounds("note-answer-40").unwrap().top(),
        last.top()
    );
    let undo = if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    };
    visual.simulate_keystrokes(undo);
    view.read_with(&visual, |app, _| {
        assert_eq!(app.notebook.notes.texts[1], "");
        assert_eq!(app.notebook.notes.texts[2], "Other page");
    });
    switch(&mut visual, 2);
    visual.simulate_keystrokes(undo);
    view.read_with(&visual, |app, _| {
        assert_eq!(app.notebook.notes.texts[2], "")
    });
}

#[gpui::test]
fn notes_follow_the_caret_on_paste_and_keep_rates_when_offline(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    visual.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.open_page(Page::Notes, w, cx);
            app.note_page(1, w, cx);
            cx.notify();
        })
    });
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let text = format!(
        "{}\n{}1/0\n500 usd to try",
        "Long note ".repeat(60),
        "12+3\n".repeat(40)
    );
    visual.simulate_input(&text);
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let last = visual.debug_bounds("note-answer-42").unwrap();
    assert!(
        last.top() > px(0.) && last.bottom() < minimum_window_size().height,
        "{last:?}"
    );
    view.update(&mut visual, |app, cx| {
        assert_eq!(app.notebook.notes.texts[1], text);
        app.request_rates(cx, || {
            let json = r#"{"base":"EUR","date":"2100-01-01","rates":{"USD":1.25,"TRY":50}}"#;
            Some((json.to_owned(), calculator::notes::Rates::parse(json)?))
        });
    });
    visual.run_until_parked();
    view.update(&mut visual, |app, cx| {
        assert!(app.notebook.notes.cached_rates.is_some());
        app.request_rates(cx, || None);
    });
    visual.run_until_parked();
    view.read_with(&visual, |app, _| {
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|s| s.contains("Previous rates kept"))
        );
        assert!(
            app.notebook
                .notes
                .cached_rates
                .as_deref()
                .is_some_and(|s| s.contains("2100-01-01"))
        );
    });
}

#[gpui::test]
fn all_calculator_keys_fit_the_minimum_window(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    for viewport in [
        size(px(860.), px(640.)),
        size(px(420.), px(580.)),
        size(px(380.), px(560.)),
        minimum_window_size(),
    ] {
        for scientific in [false, true] {
            visual.simulate_resize(viewport);
            view.update(&mut visual, |app, cx| {
                app.notebook.scientific = scientific;
                cx.notify();
            });
            visual.run_until_parked();
            visual.update(|window, cx| {
                window.draw(cx).clear();
            });
            let keys = "clear backspace % / 7 8 9 * 4 5 6 - 1 2 3 + negate 0 . equals";
            let scientific_keys = "( ) ^2 sqrt( ans sin( cos( tan( ln( log( asin( acos( atan( exp( abs( pi e ^ ! reciprocal";
            for key in keys
                .split_whitespace()
                .chain(scientific_keys.split_whitespace().filter(|_| scientific))
            {
                let bounds = visual.debug_bounds(key).unwrap_or_else(|| {
                    panic!("{key} is missing at {viewport:?}, scientific={scientific}")
                });
                assert!(
                    bounds.left() >= px(0.)
                        && bounds.top() >= px(0.)
                        && bounds.right() <= viewport.width
                        && bounds.bottom() <= viewport.height,
                    "{key} is clipped: {bounds:?}, viewport={viewport:?}, scientific={scientific}"
                );
                assert!(bounds.size.width >= px(32.) && bounds.size.height >= px(28.));
            }
            let eq = visual.debug_bounds("equals").unwrap();
            assert!(
                viewport.height - eq.bottom() <= px(16.),
                "dead space below equals at {viewport:?}, scientific={scientific}: bottom={:?}",
                eq.bottom()
            );
            if viewport.width < px(740.) {
                let clear = visual.debug_bounds("clear").unwrap();
                let left_margin = f32::from(clear.left());
                let right_margin = f32::from(viewport.width - eq.right());
                assert!(
                    (left_margin - right_margin).abs() <= 1.5,
                    "asymmetric outer margins at {viewport:?}: left={left_margin}, right={right_margin}"
                );
                let widths: Vec<f32> = ["7", "8", "9", "*"]
                    .into_iter()
                    .map(|k| f32::from(visual.debug_bounds(k).unwrap().size.width))
                    .collect();
                for w in &widths[1..] {
                    assert!(
                        (w - widths[0]).abs() <= 1.5,
                        "unequal key widths at {viewport:?}: {widths:?}"
                    );
                }
            }
        }
    }
}

#[gpui::test]
fn keyboard_calculates_and_continues_after_a_committed_result(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "4 2 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "42");
        assert_eq!(app.notebook.answer, "42");
        assert_eq!(app.notebook.entries.last().unwrap().expression, "42");
    });
    cx.simulate_keystrokes(window.into(), "+ 8 enter");
    view.read_with(cx, |app, _| {
        assert_eq!(app.notebook.answer, "50");
        assert_eq!(app.notebook.entries.last().unwrap().expression, "ans+8");
    });
}

#[gpui::test]
fn history_search_does_not_commit_a_calculation(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    window
        .update(cx, |_, window, cx| {
            view.update(cx, |app, cx| {
                app.search.update(cx, |input, cx| input.focus(window, cx));
            })
        })
        .unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes(window.into(), "1 2 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.search.read(cx).value().as_ref(), "12");
        assert_eq!(app.notebook.entries.len(), 4);
        assert_eq!(app.notebook.answer, "5040");
    });
    cx.simulate_keystrokes(window.into(), "escape");
    view.read_with(cx, |app, cx| {
        assert!(app.search.read(cx).value().is_empty())
    });
}

#[gpui::test]
fn equals_after_a_comparison_operator_remains_part_of_the_expression(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "3 < = 4 enter");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "3<=4");
        assert_eq!(app.notebook.answer, "1");
    });
}

#[gpui::test]
fn shortcut_navigation_keeps_the_saved_notebook_and_returns_to_the_calculator(
    cx: &mut TestAppContext,
) {
    let (window, view) = demo(cx);
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    for (key, page) in [
        ("2", Page::Converter),
        ("3", Page::Formulas),
        ("4", Page::Notes),
        ("1", Page::Calculator),
    ] {
        cx.simulate_keystrokes(window.into(), &format!("{modifier}-{key}"));
        view.read_with(cx, |app, _| {
            assert_eq!(app.page, page);
            assert_eq!(app.notebook.workspace, page.key());
            assert_eq!(app.notebook.answer, "5040");
        });
    }
    cx.simulate_keystrokes(window.into(), &format!("{modifier}-m"));
    view.read_with(cx, |app, _| assert!(app.notebook.compact_mode));
    cx.simulate_keystrokes(window.into(), &format!("{modifier}-t"));
    view.read_with(cx, |app, _| assert!(app.notebook.always_on_top));
}

#[gpui::test]
fn keyboard_blocks_arbitrary_text_and_highlights_pressed_key(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    cx.simulate_keystrokes(window.into(), "h e l l o");
    view.read_with(cx, |app, cx| {
        assert_eq!(
            app.expression.read(cx).value().as_ref(),
            "(2400 + 1800) * 1.2"
        );
    });
    cx.simulate_keystrokes(window.into(), "7");
    view.read_with(cx, |app, cx| {
        assert_eq!(app.expression.read(cx).value().as_ref(), "7");
        assert_eq!(app.active_key, Some("7"));
    });
}

#[gpui::test]
fn incomplete_operator_holds_preview_without_shifting_layout(cx: &mut TestAppContext) {
    let (window, view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_resize(minimum_window_size());
    visual.simulate_keystrokes("escape 7");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let eq_before = visual.debug_bounds("equals").unwrap();

    visual.simulate_keystrokes("/");
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let eq_after = visual.debug_bounds("equals").unwrap();

    assert_eq!(eq_before.bottom(), eq_after.bottom());
    view.read_with(&visual, |app, _| {
        assert_eq!(app.submitted_error, None);
        assert_eq!(app.preview_cache.live_error, None);
        assert_eq!(
            app.preview_cache.live_value.map(|v| v.text()),
            Some("7".to_owned())
        );
    });
}

#[gpui::test]
fn fullscreen_studio_bounds_calculator_proportionally(cx: &mut TestAppContext) {
    let (window, _view) = demo(cx);
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let viewport = size(px(1440.), px(900.));
    visual.simulate_resize(viewport);
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear());
    let eq = visual.debug_bounds("equals").unwrap();
    assert!(
        eq.right() <= viewport.width && eq.bottom() <= viewport.height,
        "clipped in fullscreen: {eq:?}"
    );
    assert!(
        eq.size.width <= px(160.),
        "equals key stretched too wide in fullscreen: {:?}",
        eq.size.width
    );
}
