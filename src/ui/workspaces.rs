use super::{app::Calc, theme::*};
use calculator::{model::Notebook, units};
use gpui::{prelude::*, *};
use rust_decimal::Decimal;

/// A converted amount as the converter shows it: like a calculator result, a
/// fraction keeps only the 15 significant digits it can vouch for, while
/// **Copy** still hands over every stored digit.
fn conversion_text(notebook: &Notebook, value: Decimal) -> String {
    notebook.show_value(&value.normalize().to_string(), true)
}

impl Calc {
    pub fn converter(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let [category, from, to] = self.converter;
        let units = units::CATEGORIES[category].units;
        let input = self.convert.read(cx).value();
        let result = self
            .notebook
            .evaluate(&input)
            .map(|(_, value)| value.number)
            .map_err(|error| error.message);
        let converted = result
            .clone()
            .and_then(|value| units::convert(value, category, from, to));
        column()
            .gap_3()
            .child(self.title("Convert units"))
            .child(
                row()
                    .gap(px(4.))
                    .flex_wrap()
                    .p(px(3.))
                    .rounded(px(11.))
                    .bg(p.bar)
                    .children(units::CATEGORIES.iter().enumerate().map(|(i, category)| {
                        let active = self.converter[0] == i;
                        self.button(
                            ("category", i),
                            category.name,
                            active,
                            cx,
                            move |app, _, _| {
                                app.converter = [i, 0, 1];
                                app.notebook.converter = Some(app.converter);
                                app.unit_menu = None;
                            },
                        )
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .px_2()
                        .border_0()
                        .rounded(px(8.))
                        .bg(if active { p.accent_fill } else { p.bar })
                        .text_color(if active {
                            p.accent_text
                        } else {
                            p.muted
                        })
                    })),
            )
            .child(
                p.card()
                    .p_4()
                    .gap_3()
                    .child(
                        column()
                            .gap_2()
                            .child(
                                row()
                                    .justify_between()
                                    .gap_2()
                                    .child(self.section_heading("FROM"))
                                    .child(self.unit_button(1, units[from], cx)),
                            )
                            .when(self.unit_menu == Some(1), |c| {
                                c.child(self.unit_choices(1, units, cx))
                            })
                            .child(self.entry(&self.convert).text_size(rems(1.15))),
                    )
                    .child(
                        row().justify_center().child(
                            self.button("swap", "⇄ Swap", false, cx, |app, _, _| {
                                app.converter.swap(1, 2);
                                app.notebook.converter = Some(app.converter);
                            })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .px_3()
                            .bg(p.key_num),
                        ),
                    )
                    .child(
                        column()
                            .gap_2()
                            .child(
                                row()
                                    .justify_between()
                                    .gap_2()
                                    .child(self.section_heading("TO"))
                                    .child(self.unit_button(2, units[to], cx)),
                            )
                            .when(self.unit_menu == Some(2), |c| {
                                c.child(self.unit_choices(2, units, cx))
                            })
                            .child(
                                div().w_full().rounded(px(12.)).bg(p.bar).p_3().child(
                                    match converted {
                                        Ok(value) => row()
                                            .gap_2()
                                            .child(
                                                row()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .min_w_0()
                                                            .text_color(p.text)
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_size(rems(2.0))
                                                            .truncate()
                                                            .child(conversion_text(
                                                                &self.notebook,
                                                                value,
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_color(p.accent)
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_size(rems(1.2))
                                                            .child(units[to].symbol),
                                                    ),
                                            )
                                            .child(self.copy_decimal("copy-conversion", value, cx)),
                                        Err(error) => {
                                            row().text_color(p.danger).text_sm().child(error)
                                        }
                                    },
                                ),
                            ),
                    ),
            )
            .when_some(result.ok(), |c, value| {
                c.child(
                    p.card()
                        .p_3()
                        .gap_1()
                        .child(self.section_heading("ALL UNITS").pb_1())
                        .children(units.iter().enumerate().filter_map(|(i, unit)| {
                            let converted = units::convert(value, category, from, i).ok()?;
                            let active = i == to;
                            Some(
                                self.control(
                                    ("conversion-row", i),
                                    row()
                                        .w_full()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if active { p.accent } else { p.muted })
                                                .child(unit.name),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text)
                                                .child(format!(
                                                    "{} {}",
                                                    conversion_text(&self.notebook, converted),
                                                    unit.symbol
                                                )),
                                        ),
                                    active,
                                    cx,
                                    move |app, _, _| {
                                        app.converter[2] = i;
                                        app.notebook.converter = Some(app.converter);
                                        app.unit_menu = None;
                                    },
                                )
                                .w_full()
                                .px_2()
                                .py(px(6.)),
                            )
                        })),
                )
            })
            .into_any_element()
    }

    fn unit_button(&self, side: usize, unit: units::Unit, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette;
        self.button(
            ("unit", side),
            format!("{} ({}) ▾", unit.name, unit.symbol),
            self.unit_menu == Some(side),
            cx,
            move |app, _, _| {
                app.unit_menu = if app.unit_menu == Some(side) {
                    None
                } else {
                    Some(side)
                };
            },
        )
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .px_3()
        .rounded(px(9.))
        .bg(if self.unit_menu == Some(side) {
            p.selected
        } else {
            p.bar
        })
    }

    fn unit_choices(&self, side: usize, units: &[units::Unit], cx: &mut Context<Self>) -> Div {
        let p = self.palette;
        row()
            .gap_1()
            .flex_wrap()
            .p_2()
            .rounded(px(10.))
            .bg(p.bar)
            .children(units.iter().enumerate().map(|(i, unit)| {
                self.button(
                    ("choose-unit", i),
                    format!("{} ({})", unit.name, unit.symbol),
                    self.converter[side] == i,
                    cx,
                    move |app, _, _| {
                        app.converter[side] = i;
                        app.notebook.converter = Some(app.converter);
                        app.unit_menu = None;
                    },
                )
                .text_xs()
            }))
    }

    pub fn copy_decimal(
        &self,
        id: impl Into<ElementId>,
        value: Decimal,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let text = self.notebook.copy_text(&value.normalize().to_string());
        self.button(id, "Copy", false, cx, move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        })
        .text_xs()
        .px_3()
    }
}

#[cfg(test)]
mod tests {
    use super::conversion_text;
    use calculator::{model::Notebook, numfmt::DecimalMark, units};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn convert(amount: &str, category: usize, from: usize, to: usize) -> Decimal {
        units::convert(Decimal::from_str(amount).unwrap(), category, from, to)
            .unwrap_or_else(|error| panic!("{amount} {category} {from} {to}: {error}"))
    }

    #[test]
    fn a_converted_fraction_shows_the_digits_a_result_shows() {
        let notebook = Notebook::default();
        let kilometres_in_miles = convert("1", 0, 1, 4);
        assert_eq!(
            conversion_text(&notebook, kilometres_in_miles),
            "0.621371192237334",
            "a converted fraction shows 15 significant digits"
        );
        let full = kilometres_in_miles.normalize().to_string();
        let copied = notebook.copy_text(&full);
        assert_eq!(copied, full, "Copy result keeps every stored digit");
        assert!(
            full.len() > "0.621371192237334".len(),
            "the stored value really has more digits than the shown one: {full}"
        );
        assert_eq!(
            conversion_text(&notebook, convert("1", 0, 4, 0)),
            "1\u{A0}609.344",
            "1 mile in metres"
        );
        assert_eq!(
            conversion_text(&notebook, convert("3", 6, 3, 0)),
            "10\u{A0}800",
            "3 hours in seconds"
        );
        assert_eq!(
            conversion_text(&notebook, convert("1", 7, 2, 5)),
            "0.95367431640625",
            "1 MB in MiB"
        );
    }

    #[test]
    fn the_shown_value_follows_the_decimal_mark_and_grouping() {
        let mut notebook = Notebook::default();
        notebook.numbers.mark = DecimalMark::Comma;
        assert_eq!(
            conversion_text(&notebook, convert("1234567", 0, 0, 1)),
            "1\u{A0}234,567",
            "1234567 m in km"
        );
        assert_eq!(
            conversion_text(&notebook, convert("1", 0, 1, 4)),
            "0,621371192237334",
            "the mark applies to the shown digits"
        );
    }
}
