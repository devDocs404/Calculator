use super::{
    app::Calc,
    theme::{column, row},
};
use calculator::{
    model::Notebook,
    notes::{self, Line, Rates},
};
use gpui::{prelude::*, *};
use gpui_component::{
    input::{InputEvent, InputState},
    tooltip::Tooltip,
};
use std::{collections::BTreeMap, time::Duration};

pub(super) struct Editor {
    pub input: Entity<InputState>,
    scroll: ScrollHandle,
    cursor: usize,
    // Pages are append-only. Retain the native edit history only for visited pages.
    inactive: BTreeMap<usize, (Entity<InputState>, ScrollHandle)>,
    rates: Rates,
    refresh: Option<Task<()>>,
}

impl Editor {
    pub fn new(
        book: &mut Notebook,
        demo: bool,
        window: &mut Window,
        cx: &mut Context<Calc>,
    ) -> Self {
        if demo {
            *book.notes.current() =
                "Trip budget\n500 usd to eur\n\nnights = 4\nhotel = nights * 85\nhotel + 10%\n\n120 km to mi"
                    .into();
        }
        Self {
            input: Self::input(book, window, cx),
            scroll: ScrollHandle::new(),
            cursor: 0,
            inactive: BTreeMap::new(),
            rates: Rates::load(book.notes.cached_rates.as_deref()),
            refresh: None,
        }
    }

    fn input(
        book: &mut Notebook,
        window: &mut Window,
        cx: &mut Context<Calc>,
    ) -> Entity<InputState> {
        let text = book.notes.current().clone();
        let page = book.notes.active;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .soft_wrap(false)
                .default_value(text)
                .placeholder("500 usd to eur")
        });
        cx.subscribe(&input, move |app, input, event, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(text) = app.notebook.notes.texts.get_mut(page)
            {
                *text = input.read(cx).value().to_string();
                app.dirty = true;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&input, |app, input, cx| {
            let cursor = input.read(cx).cursor();
            if input != app.notes.input || app.notes.cursor == cursor {
                return;
            }
            app.notes.cursor = cursor;
            let line = input.read(cx).cursor_position().line;
            let height = line_height(&app.notebook);
            let scroll = &app.notes.scroll;
            let top = height * line as f32;
            let bottom = top + height;
            let visible = scroll.bounds().size.height;
            let offset = -scroll.offset().y;
            if visible > height && (top < offset || bottom > offset + visible) {
                scroll.set_offset(point(px(0.), -top.min((bottom - visible).max(offset))));
            }
            cx.notify();
        })
        .detach();
        input
    }
}

fn line_height(book: &Notebook) -> Pixels {
    px((28. * book.zoom()).round())
}

// One fixed-origin, bounded request. Neither amounts nor note contents leave the app.
fn fetch_rates() -> Option<(String, Rates)> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .max_redirects(0)
        .build();
    let json = ureq::Agent::new_with_config(config)
        .get("https://api.frankfurter.dev/v1/latest")
        .call()
        .ok()?
        .body_mut()
        .with_config()
        .limit(32 * 1024)
        .read_to_string()
        .ok()?;
    let rates = Rates::parse(&json)?;
    Some((json, rates))
}

impl Calc {
    fn refresh_rates(&mut self, cx: &mut Context<Self>) {
        if self.notes.refresh.is_some() {
            return;
        }
        self.request_rates(cx, fetch_rates);
    }

    pub(super) fn request_rates(
        &mut self,
        cx: &mut Context<Self>,
        fetch: impl FnOnce() -> Option<(String, Rates)> + Send + 'static,
    ) {
        let request = cx.background_executor().spawn(async move { fetch() });
        self.notes.refresh = Some(cx.spawn(async move |this, cx| {
            let result = request.await;
            let _ = this.update(cx, |app, cx| {
                app.notes.refresh = None;
                if let Some((json, rates)) =
                    result.filter(|(_, r)| r.date() >= app.notes.rates.date())
                {
                    app.notes.rates = rates;
                    app.notebook.notes.cached_rates = Some(json);
                    app.save();
                } else {
                    app.notice = Some("Could not refresh rates. Previous rates kept.".into());
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn note_page(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        let pages = &mut self.notebook.notes;
        let previous = pages.active;
        if page == pages.texts.len() {
            pages.add();
        } else if page < pages.texts.len() {
            pages.active = page;
        } else {
            return;
        }
        if page != previous {
            let editor = &mut self.notes;
            editor
                .inactive
                .insert(previous, (editor.input.clone(), editor.scroll.clone()));
            (editor.input, editor.scroll) = editor.inactive.remove(&page).unwrap_or_else(|| {
                (
                    Editor::input(&mut self.notebook, window, cx),
                    ScrollHandle::new(),
                )
            });
            editor.cursor = editor.input.read(cx).cursor();
        }
        self.notes
            .input
            .update(cx, |input, cx| input.focus(window, cx));
        self.save();
        cx.notify();
    }

    pub fn math_notes(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let pages = &self.notebook.notes;
        let count = pages.texts.len();
        let index = pages.active;
        let header = row()
            .flex_wrap()
            .gap_2()
            .justify_between()
            .child(self.title("Math notes"))
            .child(
                row()
                    .gap_1()
                    .when(count > 1, |r| {
                        r.child(
                            self.button("notes-prev", "←", false, cx, move |app, w, cx| {
                                app.note_page(if index == 0 { count - 1 } else { index - 1 }, w, cx)
                            })
                            .text_xs()
                            .debug_selector(|| "notes-prev".into()),
                        )
                    })
                    .child(
                        div()
                            .text_xs()
                            .child(format!("Page {} / {}", index + 1, count)),
                    )
                    .when(count > 1, |r| {
                        r.child(
                            self.button("notes-next", "→", false, cx, move |app, w, cx| {
                                app.note_page((index + 1) % count, w, cx)
                            })
                            .text_xs(),
                        )
                    })
                    .child(
                        self.primary_button("notes-new", "+ New page", cx, move |app, w, cx| {
                            app.note_page(count, w, cx)
                        })
                        .text_xs()
                        .debug_selector(|| "notes-new".into()),
                    ),
            );
        let text = pages.texts.get(index).map_or("", String::as_str);
        let results = notes::evaluate(text, &self.notebook, &self.notes.rates);
        let cursor = self.notes.input.read(cx).cursor_position().line as usize;
        let line = line_height(&self.notebook);
        let mono = if cfg!(windows) {
            "Consolas"
        } else if cfg!(target_os = "macos") {
            "Menlo"
        } else {
            "monospace"
        };
        let gutter = column()
            .w(rems(2.5))
            .pr_2()
            .text_right()
            .text_xs()
            .font_family(mono)
            .text_color(p.muted)
            .children((0..results.len()).map(|i| {
                div()
                    .h(line)
                    .line_height(line)
                    .when(cursor == i, |d| {
                        d.text_color(p.accent).font_weight(FontWeight::BOLD)
                    })
                    .child((i + 1).to_string())
            }));
        let answers = column()
            .w(relative(0.37))
            .max_w(rems(20.))
            .min_w_0()
            .flex_shrink_0()
            .bg(p.bar)
            .border_l_1()
            .border_color(p.line)
            .font_family(mono)
            .text_right()
            .children(results.into_iter().enumerate().map(|(i, result)| {
                let (color, value) = match result {
                    Line::Note => (p.muted, String::new()),
                    Line::Result(value) => (p.accent, value),
                    Line::Error(message) => (p.danger, message),
                };
                div()
                    .id(("note-answer", i))
                    .debug_selector(move || format!("note-answer-{i}"))
                    .h(line)
                    .flex_shrink_0()
                    .px_2()
                    .line_height(line)
                    .text_color(color)
                    .truncate()
                    .child(value.clone())
                    .when(!value.is_empty(), |d| {
                        d.tooltip(move |w, cx| Tooltip::new(value.clone()).build(w, cx))
                    })
            }));
        let sheet = div()
            .id(("notes-sheet", index))
            .flex_1()
            .min_h(px(120.))
            .overflow_y_scroll()
            .track_scroll(&self.notes.scroll)
            .bg(p.panel)
            .border_1()
            .border_color(p.line)
            .rounded_b(px(14.))
            .child(
                div()
                    .flex()
                    .min_h_full()
                    .h(line * text.split('\n').count() as f32)
                    .child(gutter)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .debug_selector(|| "notes-editor".into())
                            .child(
                                self.field(&self.notes.input)
                                    .w_full()
                                    .h_full()
                                    .py_0()
                                    .text_size(rems(0.95))
                                    .line_height(line),
                            ),
                    )
                    .child(answers),
            );
        let refresh = if self.notes.refresh.is_some() {
            "Refreshing…"
        } else {
            "Refresh rates"
        };
        let footer = row()
            .flex_wrap()
            .gap_2()
            .justify_between()
            .child(
                p.label(format!("Frankfurter  ·  {}", self.notes.rates.date()))
                    .text_xs(),
            )
            .child(
                self.button("notes-refresh", refresh, false, cx, |app, _, cx| {
                    app.refresh_rates(cx)
                })
                .text_xs(),
            );
        column()
            .h_full()
            .w_full()
            .gap_2()
            .child(header)
            .child(
                column()
                    .flex_1()
                    .min_h(px(180.))
                    .child(
                        row()
                            .bg(p.bar)
                            .border_1()
                            .border_b_0()
                            .border_color(p.line)
                            .rounded_t(px(14.))
                            .text_color(p.muted)
                            .text_xs()
                            .px_3()
                            .py_1()
                            .justify_between()
                            .child("Notes and calculations")
                            .child("Results"),
                    )
                    .child(sheet),
            )
            .child(footer)
            .into_any_element()
    }
}
