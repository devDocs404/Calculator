use super::{
    app::{Calc, Panel},
    theme::*,
};
use calculator::{
    dates,
    engine::{self, Angle, Value},
    history, model,
};
use gpui::{prelude::*, *};
use gpui_component::{input::Backspace, tooltip::Tooltip};

use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyRole {
    Digit,
    Utility,
    Operator,
    Equals,
    Sci,
}

#[derive(PartialEq, Eq)]
struct PreviewKey {
    input: SharedString,
    committed: Option<String>,
    angle: Angle,
    answer: String,
    answer_approx: bool,
    memory: String,
    memory_approx: bool,
    vars_gen: u64,
}

#[derive(Default)]
pub(super) struct PreviewCache {
    key: Option<PreviewKey>,
    pub last_valid: Option<Value>,
    pub live_value: Option<Value>,
    pub live_fraction: Option<String>,
    pub live_error: Option<String>,
}

const ALLOWED_IDENTIFIERS: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "ln", "log", "exp", "abs",
    "sqrt", "cbrt", "round", "floor", "ceil", "min", "max", "avg", "pi", "e", "ans", "mem",
];

pub(super) fn is_allowed_calc_char(c: char) -> bool {
    c.is_ascii_digit()
        || c == ' '
        || c == '\u{A0}'
        || matches!(
            c,
            '+' | '-'
                | '*'
                | '/'
                | '%'
                | '^'
                | '!'
                | '('
                | ')'
                | '.'
                | ','
                | '<'
                | '>'
                | '='
                | ';'
                | '×'
                | '÷'
                | '−'
                | 'π'
        )
}

pub(super) fn is_allowed_calc_expression(value: &str) -> bool {
    if value.contains(['\r', '\n']) {
        return false;
    }
    let mut token = String::new();
    for c in value.chars() {
        if c.is_ascii_alphabetic() {
            token.push(c.to_ascii_lowercase());
            continue;
        }
        if !token.is_empty() {
            if !ALLOWED_IDENTIFIERS.contains(&token.as_str()) {
                return false;
            }
            token.clear();
        }
        if !is_allowed_calc_char(c) {
            return false;
        }
    }
    token.is_empty() || ALLOWED_IDENTIFIERS.contains(&token.as_str())
}

/// The fraction line shown under the result: `"= 1/8"`, or `"= 5/3 = 1 2/3"`
/// when the fraction has a whole part. The remainder is written positive so
/// `-5/2` reads `-2 1/2`.
fn fraction_text(value: Value) -> Option<String> {
    let (numerator, denominator) = engine::fraction(value, 1000)?;
    let whole = numerator / denominator;
    let rest = (numerator % denominator).abs();
    Some(if whole == 0 {
        format!("= {numerator}/{denominator}")
    } else {
        format!("= {numerator}/{denominator} = {whole} {rest}/{denominator}")
    })
}

impl Calc {
    pub fn sync_preview(&mut self, cx: &App) {
        let input = self.expression.read(cx).value();
        let key = PreviewKey {
            input: input.clone(),
            committed: self.committed.clone(),
            angle: self.notebook.angle,
            answer: self.notebook.answer.clone(),
            answer_approx: self.notebook.answer_approximate,
            memory: self.notebook.memory.clone(),
            memory_approx: self.notebook.memory_approximate,
            vars_gen: self.vars_gen,
        };
        if self.preview_cache.key.as_ref() == Some(&key) {
            return;
        }
        let empty_or_committed =
            self.committed.as_deref() == Some(input.as_ref()) || input.trim().is_empty();
        if empty_or_committed {
            let context = self.notebook.context();
            let value = Value {
                number: context.ans,
                approximate: context.ans_approximate,
            };
            self.preview_cache.last_valid = Some(value);
            self.preview_cache.live_value = Some(value);
            self.preview_cache.live_fraction = fraction_text(value);
            self.preview_cache.live_error = None;
        } else {
            match self.notebook.evaluate(&input) {
                Ok((_, value)) => {
                    self.preview_cache.last_valid = Some(value);
                    self.preview_cache.live_value = Some(value);
                    self.preview_cache.live_fraction = fraction_text(value);
                    self.preview_cache.live_error = None;
                }
                Err(error) => {
                    let trimmed = input.trim_end();
                    let mid_typing = trimmed.ends_with([
                        '+', '-', '*', '/', '^', '(', ';', '×', '÷', '−', '.', ',', '<', '>', '!',
                        '=',
                    ]) || error.message.starts_with("Expected ")
                        || error.message.starts_with("Unclosed")
                        || error.message.starts_with("Empty")
                        || error.message.starts_with("Unexpected");
                    if mid_typing {
                        self.preview_cache.live_value = self.preview_cache.last_valid;
                        self.preview_cache.live_fraction =
                            self.preview_cache.last_valid.and_then(fraction_text);
                        self.preview_cache.live_error = None;
                    } else {
                        self.preview_cache.live_value = None;
                        self.preview_cache.live_fraction = None;
                        self.preview_cache.live_error = Some(error.message);
                    }
                }
            }
        }
        self.preview_cache.key = Some(key);
    }

    pub fn preview(&self, cx: &App) -> Result<Value, engine::CalcError> {
        let input = self.expression.read(cx).value();
        if self.committed.as_deref() == Some(input.as_ref()) || input.trim().is_empty() {
            let context = self.notebook.context();
            return Ok(Value {
                number: context.ans,
                approximate: context.ans_approximate,
            });
        }
        self.notebook.evaluate(&input).map(|(_, value)| value)
    }

    pub fn flash_key(&mut self, action: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.active_key = Some(action);
        self.active_key_gen = self.active_key_gen.wrapping_add(1);
        let generation = self.active_key_gen;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(130))
                .await;
            let _ = this.update_in(cx, |app, _, cx| {
                if app.active_key_gen == generation {
                    app.active_key = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn calculate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.expression.read(cx).value();
        if input.trim().is_empty() || self.committed.as_deref() == Some(input.as_ref()) {
            return;
        }
        if let Err(error) = self.notebook.calculate(&input) {
            self.submitted_error = Some(error.message);
        } else {
            self.submitted_error = None;
            let completed = model::complete_brackets(&input).into_owned();
            if completed != input.as_ref() {
                Self::set(&self.expression, completed.clone(), window, cx);
            }
            self.committed = Some(completed);
            self.vars_gen = self.vars_gen.wrapping_add(1);
            self.dirty = true;
            self.save();
        }
        cx.notify();
    }

    pub fn focus_expression(&self, window: &mut Window, cx: &mut App) {
        self.expression
            .update(cx, |input, cx| input.focus(window, cx));
    }

    pub fn insert(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let old = self.expression.read(cx).value();
        let continuation = ["+", "-", "*", "/", "^", "%", "!", "^2", "×", "÷", "−"].contains(&text);
        let start = self.committed.take().is_some()
            || (old.is_empty() && !self.notebook.answer.is_empty() && continuation);
        self.submitted_error = None;
        self.dirty = true;
        self.expression.update(cx, |input, cx| {
            if start {
                input.set_value(if continuation { "ans" } else { "" }, window, cx);
            }
            input.replace(text.to_owned(), window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    pub fn clear_expression(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.committed = None;
        self.submitted_error = None;
        self.preview_cache = PreviewCache::default();
        self.dirty = true;
        Self::set(&self.expression, "", window, cx);
        self.focus_expression(window, cx);
    }

    pub fn copy_result(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_preview(cx);
        if let Some(value) = self.preview_cache.live_value {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.notebook.copy_text(&value.exact_text()),
            ));
            self.copied_flash = true;
            self.copied_gen = self.copied_gen.wrapping_add(1);
            let generation = self.copied_gen;
            cx.notify();
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1400))
                    .await;
                let _ = this.update_in(cx, |app, _, cx| {
                    if app.copied_gen == generation {
                        app.copied_flash = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    fn calc_action(&mut self, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            "equals" => {
                self.calculate(window, cx);
                self.focus_expression(window, cx);
            }
            "clear" => self.clear_expression(window, cx),
            "backspace" => {
                self.committed = None;
                self.submitted_error = None;
                self.dirty = true;
                self.focus_expression(window, cx);
                window.dispatch_action(Box::new(Backspace), cx);
            }
            "negate" | "reciprocal" => {
                let old = self.expression.read(cx).value();
                let expression = if self.committed.is_some() {
                    "ans"
                } else {
                    old.as_ref()
                };
                if !expression.is_empty() {
                    let prefix = if action == "negate" { "-" } else { "1/" };
                    self.committed = None;
                    self.submitted_error = None;
                    self.dirty = true;
                    Self::set(
                        &self.expression,
                        format!("{prefix}({expression})"),
                        window,
                        cx,
                    );
                    self.focus_expression(window, cx);
                }
            }
            "MC" => {
                self.notebook.memory.clear();
                self.notebook.memory_approximate = false;
            }
            "MR" => self.insert("mem", window, cx),
            "MS" | "M+" | "M−" => {
                if let Ok(value) = self.preview(cx) {
                    if action == "MS" {
                        self.notebook.memory = value.exact_text();
                        self.notebook.memory_approximate = value.approximate;
                    } else if let Err(error) = self.notebook.memory_add(value, action == "M−") {
                        self.submitted_error = Some(error);
                    }
                }
            }
            _ => self.insert(action, window, cx),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn calc_key(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        action: &'static str,
        role: KeyRole,
        tight: bool,
        sci: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.palette;
        let active = self.active_key == Some(action);
        let (bg, hover_bg, active_bg, fg, weight) = match role {
            KeyRole::Equals => (
                p.accent_strong,
                p.accent_strong_hover,
                p.accent_active,
                p.accent_text,
                FontWeight::BOLD,
            ),
            KeyRole::Operator => (
                p.accent_fill,
                p.accent_hover,
                p.accent_active,
                p.accent_text,
                FontWeight::SEMIBOLD,
            ),
            KeyRole::Utility => (
                p.key_util,
                p.key_util_hover,
                p.key_util_active,
                if action == "clear" && p.high_contrast {
                    p.danger
                } else {
                    p.text
                },
                FontWeight::SEMIBOLD,
            ),
            KeyRole::Digit => (
                p.key_num,
                p.key_num_hover,
                p.key_num_active,
                p.text,
                FontWeight::SEMIBOLD,
            ),
            KeyRole::Sci => (
                p.key_op,
                p.key_hover,
                p.key_active,
                if matches!(action, "pi" | "e" | "ans") {
                    p.text
                } else {
                    p.muted
                },
                FontWeight::MEDIUM,
            ),
        };
        let text_size = match role {
            KeyRole::Operator | KeyRole::Equals => {
                if sci && tight {
                    1.2
                } else if sci {
                    1.35
                } else if tight {
                    1.45
                } else {
                    1.65
                }
            }
            KeyRole::Digit => {
                if sci && tight {
                    1.05
                } else if sci {
                    1.2
                } else if tight {
                    1.3
                } else {
                    1.45
                }
            }
            KeyRole::Utility => {
                if sci && tight {
                    0.98
                } else if sci {
                    1.1
                } else if tight {
                    1.15
                } else {
                    1.25
                }
            }
            KeyRole::Sci => {
                if tight {
                    0.82
                } else {
                    0.88
                }
            }
        };
        let radius = if sci {
            9.
        } else if tight {
            12.
        } else {
            14.
        };
        let needs_border = p.high_contrast || (p.light && role == KeyRole::Digit);
        let active_ring = if matches!(role, KeyRole::Operator | KeyRole::Equals) {
            p.accent_text
        } else {
            p.accent
        };

        div()
            .id(id)
            .debug_selector(move || action.to_owned())
            .focusable()
            .tab_stop(true)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .flex_1()
            .h_full()
            .min_w_0()
            .min_h(px(28.))
            .rounded(px(radius))
            .bg(if active { active_bg } else { bg })
            .text_color(fg)
            .font_weight(weight)
            .text_size(rems(text_size))
            .when(active, |b| b.border_2().border_color(active_ring))
            .when(!active, |b| {
                b.border_1()
                    .border_color(if needs_border { p.line } else { bg })
            })
            .hover(move |style| style.bg(if active { active_bg } else { hover_bg }))
            .focus(move |style| style.border_color(p.accent))
            .child(label)
            .on_key_down(cx.listener(move |app, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    app.dirty = true;
                    app.flash_key(action, window, cx);
                    app.calc_action(action, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |app, _, window, cx| {
                app.dirty = true;
                app.flash_key(action, window, cx);
                app.calc_action(action, window, cx);
                cx.notify();
            }))
    }

    pub fn calculator(&self, tight: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let sci = self.notebook.scientific;
        let active_error = self
            .submitted_error
            .as_ref()
            .or(self.preview_cache.live_error.as_ref());
        let (result, fraction) = if active_error.is_some() {
            ("—".to_owned(), None)
        } else if let Some(value) = self.preview_cache.live_value {
            let text = format!(
                "{}{}",
                if value.approximate { "≈ " } else { "" },
                self.notebook.show(&value.text())
            );
            (text, self.preview_cache.live_fraction.clone())
        } else {
            ("—".to_owned(), None)
        };
        let status_line: Option<(&str, Rgba)> = if let Some(err) = active_error {
            Some((err.as_str(), p.danger))
        } else {
            fraction.as_deref().map(|f| (f, p.accent))
        };
        let digits = result.chars().count();
        let result_size: f32 = match (tight, sci, digits) {
            (true, true, 0..=11) => 2.1,
            (true, true, 12..=20) => 1.55,
            (true, true, _) => 1.2,
            (true, false, 0..=11) => 2.65,
            (true, false, 12..=20) => 1.9,
            (true, false, _) => 1.35,
            (false, true, 0..=11) => 2.45,
            (false, true, 12..=20) => 1.8,
            (false, true, _) => 1.3,
            (false, false, 0..=11) => 3.15,
            (false, false, 12..=20) => 2.2,
            (false, false, _) => 1.5,
        };
        let decimal = if self.notebook.numbers.comma() {
            ","
        } else {
            "."
        };
        let keypad: [[(&'static str, &'static str, KeyRole); 4]; 5] = [
            [
                ("AC", "clear", KeyRole::Utility),
                ("⌫", "backspace", KeyRole::Utility),
                ("%", "%", KeyRole::Utility),
                ("÷", "/", KeyRole::Operator),
            ],
            [
                ("7", "7", KeyRole::Digit),
                ("8", "8", KeyRole::Digit),
                ("9", "9", KeyRole::Digit),
                ("×", "*", KeyRole::Operator),
            ],
            [
                ("4", "4", KeyRole::Digit),
                ("5", "5", KeyRole::Digit),
                ("6", "6", KeyRole::Digit),
                ("−", "-", KeyRole::Operator),
            ],
            [
                ("1", "1", KeyRole::Digit),
                ("2", "2", KeyRole::Digit),
                ("3", "3", KeyRole::Digit),
                ("+", "+", KeyRole::Operator),
            ],
            [
                ("±", "negate", KeyRole::Digit),
                ("0", "0", KeyRole::Digit),
                (decimal, decimal, KeyRole::Digit),
                ("=", "equals", KeyRole::Equals),
            ],
        ];
        let scientific: [[(&'static str, &'static str); 5]; 4] = [
            [
                ("(", "("),
                (")", ")"),
                ("x²", "^2"),
                ("√", "sqrt("),
                ("ans", "ans"),
            ],
            [
                ("sin", "sin("),
                ("cos", "cos("),
                ("tan", "tan("),
                ("ln", "ln("),
                ("log", "log("),
            ],
            [
                ("asin", "asin("),
                ("acos", "acos("),
                ("atan", "atan("),
                ("exp", "exp("),
                ("abs", "abs("),
            ],
            [
                ("π", "pi"),
                ("e", "e"),
                ("xʸ", "^"),
                ("x!", "!"),
                ("1/x", "reciprocal"),
            ],
        ];
        let key_gap = if tight && sci {
            4.
        } else if sci {
            5.
        } else if tight {
            6.
        } else {
            8.
        };
        let sci_rows = scientific
            .iter()
            .enumerate()
            .map(|(i, keys)| {
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .gap(px(key_gap))
                    .children(keys.iter().enumerate().map(|(j, &(label, action))| {
                        self.calc_key(
                            ("scientific", i * 5 + j),
                            label,
                            action,
                            KeyRole::Sci,
                            tight,
                            sci,
                            cx,
                        )
                    }))
            })
            .collect::<Vec<_>>();
        let std_rows = keypad
            .iter()
            .enumerate()
            .map(|(i, keys)| {
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .gap(px(key_gap))
                    .children(keys.iter().enumerate().map(|(j, &(label, action, role))| {
                        self.calc_key(("key", i * 4 + j), label, action, role, tight, sci, cx)
                    }))
            })
            .collect::<Vec<_>>();

        let next_angle = match self.notebook.angle {
            Angle::Degrees => Angle::Radians,
            Angle::Radians => Angle::Degrees,
        };
        let angle_label = match self.notebook.angle {
            Angle::Degrees => "DEG",
            Angle::Radians => "RAD",
        };
        let display_zone = column()
            .flex_shrink_0()
            .px(px(2.))
            .gap(px(if tight && sci { 1. } else { 3. }))
            .child(
                row()
                    .h(px(26.))
                    .gap_1()
                    .child(
                        row()
                            .p(px(2.))
                            .gap(px(2.))
                            .rounded(px(8.))
                            .bg(p.bar)
                            .children([("Std", false), ("Sci", true)].map(|(label, mode)| {
                                let active = self.notebook.scientific == mode;
                                self.control(
                                    if mode { "Scientific" } else { "Standard" },
                                    div()
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .child(label),
                                    active,
                                    cx,
                                    move |app, window, cx| {
                                        app.notebook.scientific = mode;
                                        app.focus_expression(window, cx);
                                    },
                                )
                                .text_xs()
                                .h(px(22.))
                                .py_0()
                                .px_2()
                                .border_0()
                                .rounded(px(6.))
                                .bg(if active { p.key_num } else { p.bar })
                                .text_color(if active {
                                    p.text
                                } else {
                                    p.muted
                                })
                            })),
                    )
                    .when(sci, |r| {
                        r.child(
                            self.button(
                                angle_label,
                                angle_label,
                                false,
                                cx,
                                move |app, window, cx| {
                                    app.notebook.angle = next_angle;
                                    app.focus_expression(window, cx);
                                },
                            )
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .h(px(22.))
                            .py_0()
                            .px_2()
                            .border_0()
                            .rounded(px(6.))
                            .bg(p.bar)
                            .text_color(p.accent),
                        )
                    })
                    .when(!self.notebook.memory.is_empty(), |r| {
                        r.child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(6.))
                                .bg(p.selected)
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.accent)
                                .child(format!(
                                    "M {}",
                                    self.notebook.show_value(
                                        &self.notebook.memory,
                                        self.notebook.memory_approximate
                                    )
                                )),
                        )
                    })
                    .child(div().flex_1())
                    .child(if self.copied_flash {
                        self.control(
                            "copy-result",
                            row()
                                .gap_1()
                                .child(icon("check", p.accent).size(px(12.)))
                                .child("Copied"),
                            true,
                            cx,
                            |app, window, cx| app.copy_result(window, cx),
                        )
                        .h(px(24.))
                        .px_2()
                        .py_0()
                        .border_0()
                        .bg(p.selected)
                        .text_color(p.accent)
                        .text_xs()
                        .rounded(px(6.))
                    } else {
                        self.control(
                            "copy-result",
                            icon("copy", p.muted).size(px(14.)),
                            false,
                            cx,
                            |app, window, cx| app.copy_result(window, cx),
                        )
                        .size(px(24.))
                        .p_0()
                        .border_0()
                        .bg(p.bg)
                        .rounded(px(6.))
                        .tooltip(|window, cx| Tooltip::new("Copy result").build(window, cx))
                    }),
            )
            .child(
                self.field(&self.expression)
                    .text_size(rems(if tight { 0.98 } else { 1.08 }))
                    .text_color(p.muted)
                    .px_1()
                    .w_full(),
            )
            .child(
                column()
                    .gap_0()
                    .child(
                        div()
                            .id("result-display")
                            .cursor_pointer()
                            .w_full()
                            .text_right()
                            .text_size(rems(result_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .truncate()
                            .child(result)
                            .tooltip(|window, cx| Tooltip::new("Click to copy").build(window, cx))
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.copy_result(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .h(px(18.))
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_end()
                            .overflow_hidden()
                            .when_some(status_line, |c, (text, color)| {
                                c.child(
                                    div()
                                        .w_full()
                                        .text_right()
                                        .text_xs()
                                        .text_color(color)
                                        .truncate()
                                        .child(text.to_owned()),
                                )
                            }),
                    ),
            );

        let memory_empty = self.notebook.memory.is_empty();
        let memory_strip = row().flex_shrink_0().gap(px(4.)).w_full().children(
            ["MC", "MR", "MS", "M+", "M−"].map(|label| {
                let dim = memory_empty && matches!(label, "MC" | "MR");
                self.button(label, label, false, cx, move |app, window, cx| {
                    app.calc_action(label, window, cx)
                })
                .flex_1()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .h(px(if tight && sci { 20. } else { 24. }))
                .p_0()
                .border_0()
                .rounded(px(6.))
                .bg(p.bg)
                .text_color(if dim { p.muted } else { p.text })
            }),
        );

        column()
            .size_full()
            .min_h_0()
            .gap(px(if tight && sci {
                5.
            } else if tight {
                6.
            } else {
                8.
            }))
            .child(display_zone)
            .child(memory_strip)
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .gap(px(key_gap))
                    .when(sci, |c| c.children(sci_rows))
                    .children(std_rows),
            )
            .when(!self.notebook.variables.is_empty(), |c| {
                c.child(row().flex_shrink_0().gap_1().flex_wrap().pt_1().children(
                    self.notebook.variables.iter().map(|(name, value)| {
                        let insert = name.clone();
                        let remove = name.clone();
                        row()
                            .gap_0()
                            .child(
                                self.button(
                                    SharedString::from(format!("var-{name}")),
                                    format!(
                                        "{name} = {}",
                                        self.notebook.show_value(&value.value, value.approximate)
                                    ),
                                    false,
                                    cx,
                                    move |app, window, cx| app.insert(&insert, window, cx),
                                )
                                .text_xs()
                                .py_0(),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("remove-var-{name}")),
                                    "×",
                                    false,
                                    cx,
                                    move |app, _, _| {
                                        app.notebook.variables.remove(&remove);
                                        app.vars_gen = app.vars_gen.wrapping_add(1);
                                    },
                                )
                                .text_xs()
                                .py_0()
                                .px_1(),
                            )
                    }),
                ))
            })
            .into_any_element()
    }

    pub fn history(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let query = model::fold(&self.search.read(cx).value());
        let offset = dates::local_offset_seconds();
        let today = dates::today();
        let mut previous = None;
        let mut entries = Vec::new();
        for (index, entry) in self.notebook.entries.iter().enumerate().rev() {
            let result = self.notebook.show(&entry.result);
            if !query.is_empty()
                && !model::fold(&format!("{} {} {result}", entry.expression, entry.result))
                    .contains(&query)
            {
                continue;
            }
            let day = dates::local_day(entry.timestamp, offset);
            if previous != Some(day) {
                entries.push(
                    p.label(super::history_display::day_heading(day, today))
                        .pt_1()
                        .text_xs()
                        .into_any_element(),
                );
                previous = Some(day);
            }
            let expression = entry.expression.clone();
            let copy = self.notebook.copy_text(&entry.result);
            let angle = entry.angle;
            entries.push(
                p.card()
                    .p_3()
                    .gap_1()
                    .child(
                        row()
                            .gap_2()
                            .child(
                                self.button(
                                    ("reuse", index),
                                    expression.clone(),
                                    false,
                                    cx,
                                    move |app, window, cx| {
                                        app.open_page(super::app::Page::Calculator, window, cx);
                                        app.committed = None;
                                        app.submitted_error = None;
                                        app.notebook.angle = angle;
                                        Self::set(&app.expression, expression.clone(), window, cx);
                                    },
                                )
                                .flex_1()
                                .justify_start()
                                .min_w_0()
                                .overflow_hidden()
                                .border_0()
                                .bg(p.panel)
                                .px_1()
                                .py_0()
                                .text_xs()
                                .text_color(p.muted),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(p.muted)
                                    .child(super::history_display::time(entry.timestamp, offset)),
                            ),
                    )
                    .child(
                        row()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(rems(1.2))
                                    .text_color(p.text)
                                    .font_weight(FontWeight::BOLD)
                                    .truncate()
                                    .child(format!(
                                        "{}{}",
                                        if entry.approximate { "≈ " } else { "" },
                                        result
                                    )),
                            )
                            .child(
                                self.button(
                                    ("pin", index),
                                    if entry.pinned { "Unpin" } else { "Pin" },
                                    entry.pinned,
                                    cx,
                                    move |app, _, _| {
                                        if let Some(entry) = app.notebook.entries.get_mut(index) {
                                            entry.pinned = !entry.pinned;
                                        }
                                    },
                                )
                                .text_xs()
                                .px_2()
                                .py_0(),
                            )
                            .child(
                                self.button(
                                    ("copy-entry", index),
                                    "Copy",
                                    false,
                                    cx,
                                    move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copy.clone(),
                                        ))
                                    },
                                )
                                .text_xs()
                                .px_2()
                                .py_0(),
                            )
                            .child(
                                self.button(
                                    ("delete-entry", index),
                                    "×",
                                    false,
                                    cx,
                                    move |app, _, _| {
                                        app.notebook.delete_history(index);
                                    },
                                )
                                .text_xs()
                                .px_2()
                                .py_0(),
                            ),
                    )
                    .into_any_element(),
            );
        }
        column()
            .gap_3()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .child(
                        row()
                            .gap_2()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("History"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(1.))
                                    .rounded(px(6.))
                                    .bg(p.bar)
                                    .text_xs()
                                    .text_color(p.muted)
                                    .child(self.notebook.entries.len().to_string()),
                            ),
                    )
                    .when(self.panel == Panel::History, |r| {
                        r.child(
                            self.button("close-history", "Back", false, cx, |app, window, cx| {
                                app.open_panel(Panel::History, window, cx)
                            })
                            .text_xs(),
                        )
                    }),
            )
            .child(self.entry(&self.search))
            .child(
                row()
                    .gap_1()
                    .flex_wrap()
                    .children(
                        [
                            ("Import", HistoryFile::Import),
                            ("Backup", HistoryFile::Backup),
                            ("CSV", HistoryFile::Csv),
                        ]
                        .map(|(label, action)| {
                            self.button(label, label, false, cx, move |app, window, cx| {
                                app.history_file(action, window, cx)
                            })
                            .text_xs()
                            .px_2()
                            .py_0()
                        }),
                    )
                    .when(self.notebook.can_undo_history(), |r| {
                        r.child(
                            self.button("undo-history", "Undo", false, cx, |app, _, _| {
                                if let Err(error) = app.notebook.undo_history() {
                                    app.notice = Some(error);
                                }
                            })
                            .text_xs()
                            .px_2()
                            .py_0(),
                        )
                    })
                    .when(
                        self.notebook.entries.iter().any(|entry| !entry.pinned),
                        |r| {
                            r.child(
                                self.button(
                                    "clear-history",
                                    "Clear",
                                    false,
                                    cx,
                                    |_app, window, cx| {
                                        let prompt = window.prompt(
                                            PromptLevel::Warning,
                                            "Clear history?",
                                            Some("Pinned entries will stay."),
                                            &[
                                                PromptButton::ok("Clear"),
                                                PromptButton::cancel("Cancel"),
                                            ],
                                            cx,
                                        );
                                        cx.spawn_in(window, async move |this, cx| {
                                            if prompt.await == Ok(0) {
                                                let _ = this.update_in(cx, |app, _, cx| {
                                                    app.notebook.clear_unpinned_history();
                                                    app.save();
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    },
                                )
                                .text_xs()
                                .px_2()
                                .py_0(),
                            )
                        },
                    ),
            )
            .when_some(self.pending_history.as_ref(), |c, incoming| {
                c.child(
                    p.card()
                        .p_2()
                        .gap_2()
                        .child(format!("Import history ({})", incoming.len()))
                        .child(
                            row()
                                .gap_2()
                                .child(self.button(
                                    "confirm-import",
                                    "Import",
                                    true,
                                    cx,
                                    |app, _, _| {
                                        if let Some(entries) = app.pending_history.take() {
                                            match app.notebook.import_history(&entries) {
                                                Ok(count) => {
                                                    app.notice =
                                                        Some(format!("History imported · {count}"))
                                                }
                                                Err(error) => app.notice = Some(error),
                                            }
                                        }
                                    },
                                ))
                                .child(self.button(
                                    "cancel-import",
                                    "Cancel",
                                    false,
                                    cx,
                                    |app, _, _| app.pending_history = None,
                                )),
                        ),
                )
            })
            .when(entries.is_empty(), |c| {
                c.child(
                    p.label(if query.is_empty() {
                        "No calculations yet"
                    } else {
                        "No matching calculations"
                    })
                    .py_3(),
                )
            })
            .children(entries)
    }

    fn history_file(&mut self, action: HistoryFile, window: &mut Window, cx: &mut Context<Self>) {
        if self.file_busy || self.pending_history.is_some() {
            return;
        }
        self.file_busy = true;
        let output = match action {
            HistoryFile::Import => Ok(Vec::new()),
            HistoryFile::Backup => history::encode(&self.notebook.entries),
            HistoryFile::Csv => Ok(self.notebook.export_csv().into_bytes()),
        };
        let title = match action {
            HistoryFile::Import => "Import history",
            HistoryFile::Backup => "Back up history",
            HistoryFile::Csv => "Export CSV",
        };
        let task = cx.background_executor().spawn(async move {
            let output = output?;
            let dialog = rfd::FileDialog::new().set_title(title);
            if matches!(action, HistoryFile::Import) {
                return dialog
                    .add_filter("JSON", &["json"])
                    .pick_file()
                    .map(|path| history::read_backup(&path))
                    .transpose();
            }
            let (ext, name) = match action {
                HistoryFile::Csv => ("csv", "calculator-history.csv"),
                _ => ("json", "calculator-history.json"),
            };
            if let Some(path) = dialog
                .add_filter(ext, &[ext])
                .set_file_name(name)
                .save_file()
            {
                history::write_file(&path, &output)?;
            }
            Ok(None)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |app, _, cx| {
                app.file_busy = false;
                match result {
                    Ok(incoming) => app.pending_history = incoming,
                    Err(error) => app.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[derive(Clone, Copy)]
enum HistoryFile {
    Import,
    Backup,
    Csv,
}

#[cfg(test)]
mod tests {
    use super::{fraction_text, is_allowed_calc_expression};
    use calculator::engine::{Context, Value, evaluate};

    #[test]
    fn text_validator_blocks_words_and_allows_math_expressions() {
        for valid in [
            "",
            "1250 * 12",
            "sin(30)+ans",
            "sqrt(144) + 8^2",
            "3<=4",
            "1e-5 + mem * pi",
            "12.5%",
        ] {
            assert!(is_allowed_calc_expression(valid), "should allow {valid:?}");
        }
        for invalid in ["hello", "abc", "7+foo", "calculator", "x"] {
            assert!(
                !is_allowed_calc_expression(invalid),
                "should reject {invalid:?}"
            );
        }
    }

    fn value(expression: &str) -> Value {
        evaluate(expression, Context::default())
            .unwrap_or_else(|error| panic!("{expression}: {error}"))
    }

    #[test]
    fn an_improper_fraction_also_shows_its_whole_part() {
        assert_eq!(
            fraction_text(value("1/8")).as_deref(),
            Some("= 1/8"),
            "SETUP BROKEN: a proper fraction needs no whole part"
        );
        assert_eq!(
            fraction_text(value("1/3")).as_deref(),
            Some("= 1/3"),
            "SETUP BROKEN: 1/3 shows its fraction"
        );
        assert_eq!(
            fraction_text(value("sqrt(2)")),
            None,
            "SETUP BROKEN: sqrt(2) has no small-denominator fraction"
        );
        assert_eq!(
            fraction_text(value("2")),
            None,
            "SETUP BROKEN: a whole number shows no fraction"
        );
        assert_eq!(
            fraction_text(value("999/1000")).as_deref(),
            Some("= 999/1000"),
            "the largest allowed denominator stays a proper fraction"
        );

        assert_eq!(
            fraction_text(value("5/3")).as_deref(),
            Some("= 5/3 = 1 2/3"),
            "the documented improper fraction also shows 1 2/3"
        );
        assert_eq!(
            fraction_text(value("7/2")).as_deref(),
            Some("= 7/2 = 3 1/2"),
            "3 1/2 under 7/2"
        );
        assert_eq!(
            fraction_text(value("-2.5")).as_deref(),
            Some("= -5/2 = -2 1/2"),
            "a negative value keeps the remainder positive"
        );
    }
}
