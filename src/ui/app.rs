use super::{storage::Storage, theme::*};
use calculator::{formulas, model::Notebook, units};
use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme,
    input::{Input, InputEvent, InputState},
    tooltip::Tooltip,
};
use std::{path::PathBuf, time::Duration};
use suite_theme::shared;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    Calculator,
    Converter,
    Formulas,
    Notes,
}

impl Page {
    pub const ALL: [Self; 4] = [
        Self::Calculator,
        Self::Converter,
        Self::Formulas,
        Self::Notes,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Calculator => "calculator",
            Self::Converter => "converter",
            Self::Formulas => "formulas",
            Self::Notes => "notes",
        }
    }

    fn short_title(self) -> &'static str {
        match self {
            Self::Calculator => "Calc",
            Self::Converter => "Units",
            Self::Formulas => "Formulas",
            Self::Notes => "Notes",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Calculator => "Calculator",
            Self::Converter => "Convert units",
            Self::Formulas => "Formulas",
            Self::Notes => "Math notes",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Calculator => "calculator",
            Self::Converter => "convert",
            Self::Formulas => "formulas",
            Self::Notes => "notes",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    Workspace,
    History,
    Settings,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Expression,
    Search,
    Convert,
    FormulaSearch,
    Formula(usize),
    Draft,
}

pub(super) struct Calc {
    pub notebook: Notebook,
    pub notes: super::notes::Editor,
    storage: Option<Storage>,
    pub page: Page,
    pub panel: Panel,
    pub palette: Palette,
    /// The suite's shared theme file and its stamp when it was read.
    suite: Option<shared::Shared>,
    suite_stamp: Option<(std::time::SystemTime, u64)>,
    pub focus: FocusHandle,
    pub expression: Entity<InputState>,
    pub search: Entity<InputState>,
    pub convert: Entity<InputState>,
    pub formula_search: Entity<InputState>,
    pub formula_inputs: Vec<Entity<InputState>>,
    pub formula_values: std::collections::BTreeMap<String, Vec<String>>,
    pub draft_form: Option<super::formulas::DraftForm>,
    pub formula_id: String,
    pub committed: Option<String>,
    pub notice: Option<String>,
    pub converter: [usize; 3],
    pub unit_menu: Option<usize>,
    pub pending_history: Option<Vec<calculator::model::Entry>>,
    pub file_busy: bool,
    pub dirty: bool,
    pub copied_flash: bool,
    pub copied_gen: u64,
    pub active_key: Option<&'static str>,
    pub active_key_gen: u64,
    pub submitted_error: Option<String>,
    pub vars_gen: u64,
    pub preview_cache: super::calculator::PreviewCache,
    last_chrome: Option<(bool, Rgba, Rgba, Rgba, bool)>,
    pub shortcut_capture: Option<super::shortcuts::Command>,
    pub screenshot: Option<PathBuf>,
}

struct Assets;

pub(super) fn minimum_window_size() -> Size<Pixels> {
    size(px(340.), px(520.))
}

fn default_window_size(compact: bool) -> Size<Pixels> {
    if compact {
        size(px(340.), px(520.))
    } else {
        size(px(380.), px(560.))
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(super::theme::icon_bytes(path).map(std::borrow::Cow::Borrowed))
    }
    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub(super) fn run(args: Vec<String>) -> Result<()> {
    let outcome = std::rc::Rc::new(std::cell::RefCell::new(Ok(())));
    let startup = outcome.clone();
    Application::new().with_assets(Assets).run(move |cx| {
        gpui_component::init(cx);
        let _ = cx.text_system().add_fonts(vec![
            std::borrow::Cow::Borrowed(include_bytes!("../../vendor/suite-tokens/fonts/Geist.ttf")),
            std::borrow::Cow::Borrowed(include_bytes!(
                "../../vendor/suite-tokens/fonts/GeistMono.ttf"
            )),
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let has_demo = args.iter().any(|s| s == "--demo");
        let has_screenshot = args.iter().any(|s| s == "--screenshot");
        let preloaded = if has_demo || has_screenshot {
            None
        } else {
            Some(Storage::open())
        };
        let initial_compact = args.iter().any(|s| s == "--compact")
            || preloaded
                .as_ref()
                .is_some_and(|res| res.as_ref().is_ok_and(|(_, book)| book.compact_mode));
        let preloaded = std::cell::Cell::new(preloaded);
        let bounds = Bounds::centered(None, default_window_size(initial_compact), cx);
        let result = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Calculator".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(minimum_window_size()),
                app_id: Some("calculator".into()),
                ..Default::default()
            },
            move |window, cx| {
                let initial_storage = preloaded.take();
                let view = cx.new(|cx| Calc::new(&args, initial_storage, window, cx));
                let weak_view = view.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    let _ = weak_view.update(cx, |app, _| app.save());
                    true
                });
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        match result {
            Ok(_) => cx.activate(true),
            Err(error) => {
                *startup.borrow_mut() = Err(error);
                cx.quit();
            }
        }
    });
    outcome.replace(Ok(()))
}

impl Calc {
    fn new(
        args: &[String],
        preloaded: Option<std::result::Result<(Storage, Notebook), String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let has = |flag: &str| args.iter().any(|arg| arg == flag);
        let arg = |flag: &str| {
            args.windows(2)
                .find(|pair| pair[0] == flag)
                .map(|pair| &pair[1])
        };
        let screenshot = arg("--screenshot").map(PathBuf::from);
        let isolated = screenshot.is_some() || has("--demo");
        let (storage, mut notebook, notice) = if isolated {
            (None, Notebook::default(), None)
        } else {
            match preloaded.unwrap_or_else(Storage::open) {
                Ok((store, book)) => (Some(store), book, None),
                Err(error) => (
                    None,
                    Notebook::default(),
                    Some(format!(
                        "Saved data could not be read. The original app.ron was kept. {error}"
                    )),
                ),
            }
        };
        if has("--compact") {
            notebook.compact_mode = true;
        }
        if has("--light") || has("--high-contrast") {
            notebook.follow_system_theme = false;
            notebook.light = has("--light");
            notebook.high_contrast = has("--high-contrast");
        }
        let mut committed = None;
        if has("--demo") {
            for expr in [
                "1280 * 0.18",
                "sqrt(144) + 8^2",
                "100 + 20%",
                "(2400 + 1800) * 1.2",
            ] {
                let _ = notebook.calculate(expr);
                committed = Some(expr.to_owned());
            }
            notebook.entries[0].pinned = true;
        }
        let page = Page::ALL
            .into_iter()
            .find(|p| has(&format!("--{}", p.key())))
            .or_else(|| {
                Page::ALL
                    .into_iter()
                    .find(|p| p.key() == notebook.workspace)
            })
            .unwrap_or(Page::Calculator);
        let converter = notebook
            .converter
            .filter(|[cat, from, to]| {
                units::CATEGORIES
                    .get(*cat)
                    .is_some_and(|c| *from < c.units.len() && *to < c.units.len())
            })
            .unwrap_or([0, 0, 1]);
        let formula_id = notebook.formula_selected.clone().unwrap_or_default();
        let mut app = Self {
            expression: Self::input(
                Field::Expression,
                committed.as_deref().unwrap_or_default(),
                "",
                window,
                cx,
            ),
            search: Self::input(Field::Search, "", "Search history", window, cx),
            convert: Self::input(Field::Convert, "1", "Value", window, cx),
            formula_search: Self::input(Field::FormulaSearch, "", "Search formulas", window, cx),
            focus: cx.focus_handle(),
            notes: super::notes::Editor::new(&mut notebook, has("--demo"), window, cx),
            storage,
            notebook,
            page,
            panel: if has("--settings") {
                Panel::Settings
            } else {
                Panel::Workspace
            },
            palette: Palette::resolve(false, false, (0x00, 0x78, 0xd4), None),
            suite: None,
            suite_stamp: None,
            formula_inputs: Vec::new(),
            formula_values: Default::default(),
            draft_form: None,
            formula_id,
            committed,
            notice,
            converter,
            unit_menu: None,
            pending_history: None,
            file_busy: false,
            dirty: false,
            copied_flash: false,
            copied_gen: 0,
            active_key: None,
            active_key_gen: 0,
            submitted_error: None,
            vars_gen: 0,
            preview_cache: Default::default(),
            last_chrome: None,
            shortcut_capture: None,
            screenshot,
        };
        if app.formula().is_none() {
            app.formula_id = formulas::builtins()[0].id.clone();
        }
        app.reset_formula_inputs(window, cx);
        app.sync_suite_theme();
        app.update_palette(window, cx);
        app.focus_page(window, cx);
        // The shared theme file may have been edited while another window had the focus.
        cx.observe_window_activation(window, |app, window, cx| {
            if window.is_window_active() && app.sync_suite_theme() {
                app.update_palette(window, cx);
                cx.notify();
            }
        })
        .detach();
        cx.observe_window_appearance(window, |app, window, cx| {
            app.update_palette(window, cx);
            cx.notify();
        })
        .detach();
        cx.on_app_quit(|app, _| {
            app.save();
            std::future::ready(())
        })
        .detach();
        if app.screenshot.is_some() {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let _ = this.update_in(cx, |app, window, cx| {
                    app.capture_screenshot(window, cx);
                });
            })
            .detach();
        } else {
            cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(3)).await;
                    if this
                        .update_in(cx, |app, window, cx| app.tick(window, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        app
    }

    pub fn input(
        field: Field,
        value: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let value = value.replace(['\r', '\n'], " ");
        let placeholder = placeholder.to_owned();
        let entity = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(value)
                .placeholder(placeholder)
                .validate(move |value, _| {
                    if field == Field::Expression {
                        super::calculator::is_allowed_calc_expression(value)
                    } else {
                        !value.contains(['\r', '\n'])
                    }
                })
        });
        cx.subscribe_in(&entity, window, move |app, _, event, window, cx| {
            match event {
                InputEvent::Change => {
                    app.dirty = true;
                    if field == Field::Expression {
                        app.submitted_error = None;
                        if app
                            .committed
                            .as_deref()
                            .is_some_and(|old| old != app.expression.read(cx).value().as_ref())
                        {
                            app.committed = None;
                        }
                    }
                }
                InputEvent::PressEnter { .. }
                    if field == Field::Expression
                        && app.page == Page::Calculator
                        && app.panel == Panel::Workspace =>
                {
                    app.calculate(window, cx)
                }
                _ => {}
            }
            cx.notify();
        })
        .detach();
        entity
    }

    pub fn field(&self, state: &Entity<InputState>) -> Input {
        Input::new(state)
            .bordered(false)
            .focus_bordered(false)
            .appearance(false)
            .px_2()
    }

    pub fn entry(&self, state: &Entity<InputState>) -> Div {
        div()
            .w_full()
            .min_w_0()
            .border_1()
            .border_color(self.palette.line)
            .rounded(px(10.))
            .bg(self.palette.bar)
            .child(self.field(state).w_full())
    }

    pub fn set(
        state: &Entity<InputState>,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let value = value.into();
        state.update(cx, |input, cx| {
            if value.contains(['\r', '\n']) {
                input.set_value(value.replace(['\r', '\n'], " "), window, cx);
            } else {
                input.set_value(value, window, cx);
            }
        });
    }

    pub fn button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        selected: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        self.control(id, div().child(text.into()), selected, cx, on_click)
    }

    pub(super) fn icon_button(
        &self,
        id: impl Into<ElementId>,
        glyph: &'static str,
        tooltip_text: &'static str,
        selected: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        self.control(
            id,
            icon(glyph, if selected { p.accent } else { p.muted }),
            selected,
            cx,
            on_click,
        )
        .size(px(26.))
        .p_0()
        .border_0()
        .bg(if selected { p.selected } else { p.bar })
        .rounded(px(7.))
        .tooltip(move |window, cx| Tooltip::new(tooltip_text).build(window, cx))
    }

    #[allow(clippy::too_many_arguments)]
    fn styled_control(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        bg: Rgba,
        hover_bg: Rgba,
        fg: Rgba,
        border: Option<Rgba>,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let accent = self.palette.accent;
        let on_click = std::rc::Rc::new(on_click);
        let keyboard = on_click.clone();
        row()
            .id(id)
            .focusable()
            .tab_stop(true)
            .gap_1()
            .justify_center()
            .cursor_pointer()
            .px_2()
            .py_1()
            .rounded(px(9.))
            .border_1()
            .border_color(border.unwrap_or(bg))
            .bg(bg)
            .text_color(fg)
            .hover(move |style| style.bg(hover_bg))
            .focus(move |style| style.border_color(accent))
            .child(content)
            .on_key_down(cx.listener(move |app, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    app.dirty = true;
                    keyboard(app, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |app, _, window, cx| {
                app.dirty = true;
                on_click(app, window, cx);
                cx.notify();
            }))
    }

    pub(super) fn primary_button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        self.styled_control(
            id,
            div().font_weight(FontWeight::SEMIBOLD).child(text.into()),
            p.accent_fill,
            p.accent_hover,
            p.accent_text,
            p.high_contrast.then_some(p.line),
            cx,
            on_click,
        )
    }

    pub(super) fn section_heading(&self, text: &'static str) -> Div {
        div()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(self.palette.muted)
            .child(text)
    }

    pub(super) fn control(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        selected: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette;
        let border = if selected {
            Some(p.accent)
        } else if p.light || p.high_contrast {
            Some(p.line)
        } else {
            None
        };
        self.styled_control(
            id,
            content,
            if selected { p.selected } else { p.key_op },
            if selected { p.selected } else { p.key_hover },
            if selected { p.accent } else { p.text },
            border,
            cx,
            on_click,
        )
    }

    pub fn title(&self, title: &'static str) -> Div {
        div()
            .text_size(px(20.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(title)
    }

    fn top_bar(
        &self,
        show_labels: bool,
        show_history: bool,
        tight: bool,
        fullscreen_studio: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.palette;
        let compact = self.notebook.compact_mode;
        let pinned = self.notebook.always_on_top;
        row()
            .h(px(if tight { 36. } else { 42. }))
            .w_full()
            .flex_shrink_0()
            .px(px(if fullscreen_studio {
                24.
            } else if tight {
                10.
            } else {
                12.
            }))
            .bg(p.bg)
            .child(
                row()
                    .w_full()
                    .when(fullscreen_studio, |r| r.max_w(px(940.)).mx_auto())
                    .gap_1()
                    .child(
                        row()
                            .gap(px(2.))
                            .p(px(2.))
                            .rounded(px(9.))
                            .bg(p.bar)
                            .children(Page::ALL.map(|page| {
                                let active = self.page == page && self.panel == Panel::Workspace;
                                let tip = page.title();
                                self.control(
                                    page.key(),
                                    row()
                                        .gap_1()
                                        .child(icon(
                                            page.icon(),
                                            if active { p.accent } else { p.muted },
                                        ))
                                        .when(show_labels, |r| {
                                            r.child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(page.short_title()),
                                            )
                                        }),
                                    active,
                                    cx,
                                    move |app, window, cx| app.open_page(page, window, cx),
                                )
                                .h(px(26.))
                                .px(px(if show_labels { 8. } else { 6. }))
                                .border_0()
                                .rounded(px(7.))
                                .relative()
                                .bg(if active { p.selected } else { p.bar })
                                .when(active, |b| {
                                    b.child(
                                        div()
                                            .absolute()
                                            .bottom_0()
                                            .left(px(suite_tokens::ink_tab::INSET))
                                            .right(px(suite_tokens::ink_tab::INSET))
                                            .h(px(suite_tokens::ink_tab::THICKNESS))
                                            .rounded(px(suite_tokens::ink_tab::RADIUS))
                                            .bg(p.accent_fill),
                                    )
                                })
                                .when(!show_labels, |b| {
                                    b.tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
                                })
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        row()
                            .gap(px(2.))
                            .p(px(2.))
                            .rounded(px(9.))
                            .bg(p.bar)
                            .when(show_history, |r| {
                                r.child(self.icon_button(
                                    "show-history",
                                    "history",
                                    "History",
                                    self.panel == Panel::History,
                                    cx,
                                    |app, window, cx| app.open_panel(Panel::History, window, cx),
                                ))
                            })
                            .child(self.icon_button(
                                "toggle-pin",
                                "pin",
                                if pinned {
                                    "Unpin window (Ctrl+T)"
                                } else {
                                    "Keep on top (Ctrl+T)"
                                },
                                pinned,
                                cx,
                                |app, window, cx| app.toggle_always_on_top(window, cx),
                            ))
                            .child(self.icon_button(
                                "toggle-compact",
                                if compact { "expand" } else { "compact" },
                                if compact {
                                    "Standard size (Ctrl+M)"
                                } else {
                                    "Compact mode (Ctrl+M)"
                                },
                                compact,
                                cx,
                                |app, window, cx| app.toggle_compact(window, cx),
                            ))
                            .child(self.icon_button(
                                "settings",
                                "settings",
                                "Settings (Ctrl+,)",
                                self.panel == Panel::Settings,
                                cx,
                                |app, window, cx| app.open_panel(Panel::Settings, window, cx),
                            )),
                    ),
            )
    }

    pub fn open_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.notebook.workspace = page.key().into();
        self.panel = Panel::Workspace;
        self.dirty = true;
        self.focus_page(window, cx);
        self.save();
    }

    pub fn open_panel(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        self.panel = if self.panel == panel {
            Panel::Workspace
        } else {
            panel
        };
        self.shortcut_capture = None;
        self.focus_page(window, cx);
    }

    pub fn toggle_compact(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notebook.compact_mode = !self.notebook.compact_mode;
        if self.notebook.compact_mode {
            self.page = Page::Calculator;
            self.notebook.workspace = Page::Calculator.key().into();
            self.panel = Panel::Workspace;
        }
        let target = if self.notebook.compact_mode {
            size(px(340.), px(520.))
        } else {
            size(px(380.), px(560.))
        };
        window.resize(target);
        self.dirty = true;
        self.focus_page(window, cx);
        self.save();
        cx.notify();
    }

    pub fn toggle_always_on_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notebook.always_on_top = !self.notebook.always_on_top;
        self.apply_chrome(window);
        self.dirty = true;
        self.save();
        cx.notify();
    }

    fn focus_page(&self, window: &mut Window, cx: &mut App) {
        let state = match (self.panel, self.page) {
            (Panel::Workspace, Page::Calculator) => Some(&self.expression),
            (Panel::Workspace, Page::Converter) => Some(&self.convert),
            (Panel::Workspace, Page::Notes) => Some(&self.notes.input),
            (Panel::History, _) => Some(&self.search),
            _ => None,
        };
        if let Some(state) = state {
            state.update(cx, |input, cx| input.focus(window, cx));
        } else {
            window.focus(&self.focus);
        }
    }

    fn palette_for(&self, window: &Window) -> Palette {
        let light = if self.notebook.follow_system_theme {
            super::system_uses_light_theme().unwrap_or_else(|| {
                matches!(
                    window.appearance(),
                    WindowAppearance::Light | WindowAppearance::VibrantLight
                )
            })
        } else {
            self.notebook.light
        };
        let high = if self.notebook.follow_system_theme {
            super::system_high_contrast()
        } else {
            self.notebook.high_contrast
        };
        let accent = self
            .notebook
            .accent
            .rgb()
            .or_else(super::system_accent_rgb)
            .unwrap_or((0x00, 0x78, 0xd4));
        Palette::resolve(light, high, accent, self.suite.as_ref())
    }

    /// Reads the suite's theme file again if it, or the setting, changed.
    pub fn sync_suite_theme(&mut self) -> bool {
        let stamp = if self.notebook.use_suite_theme {
            shared::stamp()
        } else {
            None
        };
        if stamp == self.suite_stamp {
            return false;
        }
        self.suite_stamp = stamp;
        self.suite = stamp
            .and_then(|_| shared::load(suite_tokens::App::Calculator))
            .map(|(file, _)| file);
        true
    }

    fn apply_chrome(&mut self, window: &Window) {
        let next = (
            !self.palette.light,
            self.palette.bg,
            self.palette.text,
            self.palette.line,
            self.notebook.always_on_top,
        );
        if self.last_chrome == Some(next) {
            return;
        }
        self.last_chrome = Some(next);
        super::apply_window_chrome(
            window,
            !self.palette.light,
            self.palette.bg,
            self.palette.text,
            self.palette.line,
            self.notebook.always_on_top,
        );
    }

    pub fn update_palette(&mut self, window: &mut Window, cx: &mut App) {
        self.palette = self.palette_for(window);
        let theme = Theme::global_mut(cx);
        theme.font_family = suite_tokens::font::SANS.into();
        theme.mono_font_family = suite_tokens::font::MONO.into();
        theme.colors.foreground = self.palette.text.into();
        theme.colors.muted_foreground = self.palette.muted.into();
        theme.colors.caret = self.palette.accent.into();
        theme.colors.selection = self.palette.selected.into();
        self.apply_chrome(window);
    }

    pub fn save(&mut self) {
        if let Some(storage) = &mut self.storage {
            match storage.save(&self.notebook) {
                Ok(()) => self.dirty = false,
                Err(error) => self.notice = Some(error),
            }
        } else {
            self.dirty = false;
        }
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dirty {
            self.save();
        }
        if (self.notebook.follow_system_theme
            || self.notebook.accent == calculator::model::AccentChoice::System)
            && self.palette != self.palette_for(window)
        {
            self.update_palette(window, cx);
            cx.notify();
        }
    }
}

impl Render for Calc {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_preview(cx);
        let p = self.palette;
        let viewport = window.viewport_size();
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        let zoom = self.notebook.zoom();
        let tight = self.notebook.compact_mode || width < 400. * zoom || height < 560. * zoom;
        let show_labels = width >= 470. * zoom && !self.notebook.compact_mode;
        let history_inline = width >= 740. * zoom && !self.notebook.compact_mode;
        let fullscreen_studio = !self.notebook.compact_mode
            && (width >= 1040. * zoom || (width >= 740. * zoom && height >= 780. * zoom));
        let is_calc = self.panel == Panel::Workspace && self.page == Page::Calculator;
        let is_notes = self.panel == Panel::Workspace && self.page == Page::Notes;
        window.set_rem_size(px(14. * zoom));
        let workspace = match self.panel {
            Panel::Workspace => match self.page {
                Page::Calculator => self.calculator(tight, cx),
                Page::Converter => self.converter(cx),
                Page::Formulas => self.formulas(width < 560. * zoom, cx),
                Page::Notes => self.math_notes(cx),
            },
            Panel::History => self.history(cx).into_any_element(),
            Panel::Settings => self.settings(cx).into_any_element(),
            Panel::Help => self.help(cx).into_any_element(),
        };
        column()
            .id("calculator")
            .track_focus(&self.focus)
            .size_full()
            .bg(p.bg)
            .text_color(p.text)
            .text_size(rems(1.))
            .capture_key_down(cx.listener(Self::key_down))
            .child(self.top_bar(
                show_labels,
                !(history_inline && is_calc),
                tight,
                fullscreen_studio,
                cx,
            ))
            .when_some(self.notice.clone(), |content, notice| {
                content.child(
                    row()
                        .gap_2()
                        .px_3()
                        .py_1()
                        .bg(p.selected)
                        .border_b_1()
                        .border_color(p.line)
                        .text_xs()
                        .child(div().flex_1().child(notice))
                        .child(
                            self.button("dismiss", "Dismiss", false, cx, |app, _, _| {
                                app.notice = None
                            })
                            .text_xs()
                            .py_0(),
                        ),
                )
            })
            .child(if is_calc && fullscreen_studio {
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .items_center()
                    .justify_center()
                    .p(px(24.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .max_w(px(940.))
                            .h_full()
                            .max_h(px(700.))
                            .gap(px(16.))
                            .child(
                                column()
                                    .id("workspace")
                                    .flex_1()
                                    .min_w_0()
                                    .max_w(px(560.))
                                    .h_full()
                                    .overflow_hidden()
                                    .bg(p.panel)
                                    .border_1()
                                    .border_color(p.line)
                                    .rounded(px(18.))
                                    .p(px(20.))
                                    .child(workspace),
                            )
                            .child(
                                column()
                                    .id("history-side")
                                    .w(px(340.))
                                    .h_full()
                                    .flex_shrink_0()
                                    .overflow_y_scroll()
                                    .bg(p.panel)
                                    .border_1()
                                    .border_color(p.line)
                                    .rounded(px(18.))
                                    .p(px(16.))
                                    .child(self.history(cx)),
                            ),
                    )
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(if is_calc {
                        column()
                            .id("workspace")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .px(px(if tight { 10. } else { 12. }))
                            .pt(px(if tight { 2. } else { 4. }))
                            .pb(px(if tight { 10. } else { 12. }))
                            .child(workspace)
                    } else if is_notes {
                        column()
                            .id("workspace")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .p(px(if tight { 10. } else { 16. }))
                            .child(if width >= 980. * zoom {
                                div()
                                    .w_full()
                                    .h_full()
                                    .max_w(px(940.))
                                    .mx_auto()
                                    .child(workspace)
                                    .into_any_element()
                            } else {
                                workspace
                            })
                    } else {
                        column()
                            .id("workspace")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .p(px(if tight { 10. } else { 16. }))
                            .child(div().w_full().max_w(px(760.)).mx_auto().child(workspace))
                    })
                    .when(history_inline && is_calc, |layout| {
                        layout.child(
                            column()
                                .id("history-side")
                                .w(px(270.))
                                .h_full()
                                .flex_shrink_0()
                                .overflow_y_scroll()
                                .border_l_1()
                                .border_color(p.line)
                                .bg(p.bar)
                                .p_3()
                                .child(self.history(cx)),
                        )
                    })
            })
    }
}

#[cfg(test)]
mod tests;
