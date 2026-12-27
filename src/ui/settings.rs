use super::{
    app::{Calc, Panel},
    shortcuts::{self, Command},
    theme::*,
};
use calculator::{
    model::{AccentChoice, ZOOM_STEPS},
    numfmt::DecimalMark,
};
use gpui::{prelude::*, *};

impl Calc {
    pub fn settings(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        let style = self.notebook.numbers;
        let theme = if self.notebook.follow_system_theme {
            0
        } else if self.notebook.high_contrast {
            3
        } else if self.notebook.light {
            2
        } else {
            1
        };
        let system_rgb = super::system_accent_rgb().unwrap_or((0x00, 0x78, 0xd4));

        column()
            .gap_3()
            .child(self.title("Settings"))
            .child(
                p.card()
                    .gap_3()
                    .p_4()
                    .child(self.section_heading("APPEARANCE"))
                    .child(
                        row()
                            .gap(px(3.))
                            .p(px(3.))
                            .rounded(px(11.))
                            .bg(p.bar)
                            .flex_wrap()
                            .children(
                                ["System", "Dark", "Light", "High contrast"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, label)| {
                                        let active = i == theme;
                                        self.button(
                                            label,
                                            label,
                                            active,
                                            cx,
                                            move |app, window, cx| {
                                                app.notebook.follow_system_theme = i == 0;
                                                app.notebook.light = i == 2;
                                                app.notebook.high_contrast = i == 3;
                                                app.update_palette(window, cx);
                                                app.save();
                                            },
                                        )
                                        .text_xs()
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .border_0()
                                        .rounded(px(8.))
                                        .bg(if active { p.key_num } else { p.bar })
                                        .text_color(if active { p.text } else { p.muted })
                                    }),
                            ),
                    )
                    .child(
                        row().child(
                            self.button(
                                "setting-suite-theme",
                                "Use suite theme",
                                self.notebook.use_suite_theme,
                                cx,
                                |app, window, cx| {
                                    app.notebook.use_suite_theme = !app.notebook.use_suite_theme;
                                    app.sync_suite_theme();
                                    app.update_palette(window, cx);
                                    app.save();
                                },
                            )
                            .text_xs(),
                        ),
                    )
                    .child(self.section_heading("ACCENT COLOR"))
                    .child(
                        row()
                            .gap(px(6.))
                            .flex_wrap()
                            .children(AccentChoice::ALL.map(|choice| {
                                let dot = pack_rgb(choice.rgb().unwrap_or(system_rgb));
                                let active = self.notebook.accent == choice;
                                self.control(
                                    ("accent", choice as usize),
                                    row()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .size(px(12.))
                                                .rounded_full()
                                                .bg(dot)
                                                .border_1()
                                                .border_color(p.line),
                                        )
                                        .child(choice.label()),
                                    active,
                                    cx,
                                    move |app, window, cx| {
                                        app.notebook.accent = choice;
                                        app.update_palette(window, cx);
                                        app.save();
                                    },
                                )
                                .text_xs()
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                            })),
                    )
                    .child(self.section_heading("WINDOW"))
                    .child(
                        row()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.button(
                                    "setting-compact",
                                    "Compact mode",
                                    self.notebook.compact_mode,
                                    cx,
                                    |app, window, cx| app.toggle_compact(window, cx),
                                )
                                .text_xs(),
                            )
                            .child(
                                self.button(
                                    "setting-pin",
                                    "Always on top",
                                    self.notebook.always_on_top,
                                    cx,
                                    |app, window, cx| app.toggle_always_on_top(window, cx),
                                )
                                .text_xs(),
                            ),
                    )
                    .child(self.section_heading("TEXT SIZE"))
                    .child(
                        row()
                            .gap(px(3.))
                            .p(px(3.))
                            .rounded(px(11.))
                            .bg(p.bar)
                            .flex_wrap()
                            .children(ZOOM_STEPS.into_iter().enumerate().map(|(i, zoom)| {
                                let active = (zoom - self.notebook.zoom()).abs() < 0.001;
                                self.button(
                                    ("zoom", i),
                                    format!("{}%", (zoom * 100.).round()),
                                    active,
                                    cx,
                                    move |app, _, _| {
                                        app.notebook.zoom = zoom;
                                        app.save();
                                    },
                                )
                                .text_xs()
                                .border_0()
                                .rounded(px(8.))
                                .bg(if active { p.key_num } else { p.bar })
                                .text_color(if active {
                                    p.text
                                } else {
                                    p.muted
                                })
                            })),
                    ),
            )
            .child(
                p.card()
                    .gap_3()
                    .p_4()
                    .child(self.section_heading("NUMBERS"))
                    .child(
                        row()
                            .gap(px(3.))
                            .p(px(3.))
                            .rounded(px(11.))
                            .bg(p.bar)
                            .self_start()
                            .children(
                                [
                                    (DecimalMark::Point, "Point (.)"),
                                    (DecimalMark::Comma, "Comma (,)"),
                                ]
                                .map(|(mark, label)| {
                                    let selected = match mark {
                                        DecimalMark::Point => !style.comma(),
                                        DecimalMark::Comma => style.comma(),
                                        DecimalMark::Automatic => false,
                                    };
                                    self.button(label, label, selected, cx, move |app, _, _| {
                                        app.notebook.numbers.mark = mark
                                    })
                                    .text_xs()
                                    .border_0()
                                    .rounded(px(8.))
                                    .bg(if selected { p.key_num } else { p.bar })
                                    .text_color(if selected { p.text } else { p.muted })
                                }),
                            ),
                    )
                    .child(
                        self.button(
                            "grouping",
                            "Group digits (1 000)",
                            style.grouping,
                            cx,
                            |app, _, _| {
                                app.notebook.numbers.grouping = !app.notebook.numbers.grouping;
                            },
                        )
                        .text_xs()
                        .self_start(),
                    )
                    .child(self.section_heading("DECIMAL PLACES"))
                    .child(
                        row()
                            .gap_1()
                            .flex_wrap()
                            .child(
                                self.button(
                                    "all-decimals",
                                    "All",
                                    style.decimals.is_none(),
                                    cx,
                                    |app, _, _| app.notebook.numbers.decimals = None,
                                )
                                .text_xs(),
                            )
                            .children((0..=10).map(|places| {
                                self.button(
                                    ("decimals", places as usize),
                                    places.to_string(),
                                    style.decimals == Some(places),
                                    cx,
                                    move |app, _, _| app.notebook.numbers.decimals = Some(places),
                                )
                                .text_xs()
                                .px_2()
                            })),
                    ),
            )
            .child(
                p.card()
                    .gap_2()
                    .p_4()
                    .child(
                        row()
                            .justify_between()
                            .gap_1()
                            .child(self.section_heading("KEYBOARD SHORTCUTS"))
                            .child(
                                row()
                                    .gap_1()
                                    .child(
                                        self.button(
                                            "open-help",
                                            "Help (F1)",
                                            false,
                                            cx,
                                            |app, window, cx| {
                                                app.open_panel(Panel::Help, window, cx)
                                            },
                                        )
                                        .text_xs(),
                                    )
                                    .child(
                                        self.button(
                                            "reset-shortcuts",
                                            "Reset",
                                            false,
                                            cx,
                                            |app, _, _| {
                                                app.notebook.shortcuts.clear();
                                                app.shortcut_capture = None;
                                            },
                                        )
                                        .text_xs(),
                                    ),
                            ),
                    )
                    .children(Command::ALL.map(|command| {
                        let display = if self.shortcut_capture == Some(command) {
                            "Press a shortcut…".to_owned()
                        } else {
                            shortcuts::binding(&self.notebook.shortcuts, command)
                                .map_or_else(|| "Unassigned".to_owned(), shortcuts::display)
                        };
                        row()
                            .gap_2()
                            .py(px(2.))
                            .child(div().flex_1().text_xs().child(command.title()))
                            .child(
                                self.button(
                                    SharedString::from(format!("record-{}", command.id())),
                                    display,
                                    self.shortcut_capture == Some(command),
                                    cx,
                                    move |app, window, _| {
                                        app.shortcut_capture = Some(command);
                                        window.focus(&app.focus);
                                    },
                                )
                                .text_xs()
                                .bg(p.bar)
                                .rounded(px(7.)),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("remove-{}", command.id())),
                                    "×",
                                    false,
                                    cx,
                                    move |app, _, _| {
                                        shortcuts::assign(
                                            &mut app.notebook.shortcuts,
                                            command,
                                            None,
                                        );
                                        app.shortcut_capture = None;
                                    },
                                )
                                .text_xs(),
                            )
                    })),
            )
            .child(
                p.card()
                    .gap_1()
                    .p_4()
                    .child(
                        row()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("Calculator {}", env!("CARGO_PKG_VERSION"))),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.))
                                    .rounded(px(6.))
                                    .bg(p.bar)
                                    .text_xs()
                                    .text_color(p.muted)
                                    .child("Offline"),
                            ),
                    )
                    .child(
                        p.label("Fast, private, offline desktop calculator.")
                            .text_xs(),
                    ),
            )
    }

    pub fn help(&self, cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        column()
            .gap_3()
            .child(
                row().justify_between().child(self.title("Help")).child(
                    self.button("close-help", "Back", false, cx, |app, window, cx| {
                        app.open_panel(Panel::Help, window, cx)
                    })
                    .text_xs(),
                ),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_2()
                    .child(self.section_heading("TIPS & SYNTAX").pb_1())
                    .children(
                        [
                            ("1250 * 12", "Press Enter or = to calculate."),
                            ("ans + 20%", "Use ans for the previous result."),
                            (
                                "sqrt(144)",
                                "A number next to a name or bracket multiplies.",
                            ),
                            ("round(1.234; 2)", "Use ; between function arguments."),
                            (
                                "vat = 20",
                                "Name a value, then reuse it in later expressions.",
                            ),
                        ]
                        .map(|(example, tip)| {
                            row()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    div()
                                        .w(px(130.))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.accent)
                                        .child(example),
                                )
                                .child(p.label(tip).text_xs())
                        }),
                    ),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_2()
                    .child(self.section_heading("KEYBOARD SHORTCUTS"))
                    .children(Command::ALL.into_iter().filter_map(|command| {
                        shortcuts::binding(&self.notebook.shortcuts, command).map(|key| {
                            row()
                                .gap_2()
                                .justify_between()
                                .text_xs()
                                .child(command.title())
                                .child(
                                    div()
                                        .px_2()
                                        .py(px(1.))
                                        .rounded(px(6.))
                                        .bg(p.bar)
                                        .text_color(p.muted)
                                        .child(shortcuts::display(key)),
                                )
                        })
                    })),
            )
    }
}
