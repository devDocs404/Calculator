use gpui::{Div, Rgba, Svg, div, prelude::*, px, rgb, rgba, svg};
use suite_theme::shared::Shared;
use suite_tokens::{App as SuiteApp, Mode as SuiteMode, palette as suite_palette};

pub(super) trait AlignStart: gpui::Styled + Sized {
    fn self_start(mut self) -> Self {
        self.style().align_self = Some(gpui::AlignItems::FlexStart);
        self
    }
}
impl<T: gpui::Styled> AlignStart for T {}

pub(super) fn icon(path: &'static str, color: Rgba) -> Svg {
    svg()
        .path(path)
        .size(px(16.))
        .text_color(color)
        .flex_shrink_0()
}

pub(super) fn icon_bytes(path: &str) -> Option<&'static [u8]> {
    macro_rules! outline {
        ($content:literal) => {
            concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#, $content, "</svg>").as_bytes()
        };
    }
    Some(match path {
        "calculator" => outline!(
            r#"<rect x="5" y="2.8" width="14" height="18.4" rx="3"/><path d="M8.5 7h7m-7 4h1m5 0h1m-7 4h1m5 0h1m-7 3h1m5 0h1"/>"#
        ),
        "convert" => outline!(r#"<path d="M3 8h17m-4-4 4 4-4 4m5 4H4m4-4-4 4 4 4"/>"#),
        "formulas" => outline!(
            r#"<path d="M16 4h-3c-2 0-3 2-3.5 5L8 17c-.3 2-1 3-3 3H3m4-10h7m0 5 5 5m0-5-5 5"/>"#
        ),
        "notes" => outline!(
            r#"<rect x="4" y="3" width="16" height="18" rx="2"/><path d="M8 8h8M8 12h8M8 16h3m4 0h1"/>"#
        ),
        "history" => outline!(r#"<path d="M3 12a9 9 0 1 0 3-6.7L3 8m0-5v5h5m4-1v5l3 2"/>"#),
        "compact" => outline!(r#"<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>"#),
        "expand" => outline!(r#"<path d="M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7"/>"#),
        "pin" => outline!(
            r#"<path d="m12 17 0 5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>"#
        ),
        "copy" => outline!(
            r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#
        ),
        "check" => outline!(r#"<path d="M5 13l4 4L19 7"/>"#),
        "updates" => outline!(
            r#"<path d="M20 10a8 8 0 0 0-14-4l-2 2m0-5v5h5m-5 6a8 8 0 0 0 14 4l2-2m0 5v-5h-5"/>"#
        ),
        "settings" => outline!(r#"<path d="M5 6h14M5 12h14M5 18h14m-9-14v4m5 2v4m-7 2v4"/>"#),
        "help" => outline!(
            r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 4.1 1.9C12.5 12.4 12 13 12 14m0 3h.01"/>"#
        ),
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Palette {
    pub bg: Rgba,
    pub bar: Rgba,
    pub panel: Rgba,
    pub key_num: Rgba,
    pub key_num_hover: Rgba,
    pub key_num_active: Rgba,
    pub key_util: Rgba,
    pub key_util_hover: Rgba,
    pub key_util_active: Rgba,
    pub key_op: Rgba,
    pub key_hover: Rgba,
    pub key_active: Rgba,
    pub line: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub accent_fill: Rgba,
    pub accent_hover: Rgba,
    pub accent_active: Rgba,
    pub accent_strong: Rgba,
    pub accent_strong_hover: Rgba,
    pub accent_text: Rgba,
    pub selected: Rgba,
    pub danger: Rgba,
    pub light: bool,
    pub high_contrast: bool,
}

impl Palette {
    pub fn resolve(
        light: bool,
        high_contrast: bool,
        _accent_rgb: (u8, u8, u8),
        suite: Option<&Shared>,
    ) -> Self {
        if high_contrast {
            return Self {
                bg: rgb(0x000000),
                bar: rgb(0x000000),
                panel: rgb(0x000000),
                key_num: rgb(0x000000),
                key_num_hover: rgb(0x262626),
                key_num_active: rgb(0x404040),
                key_util: rgb(0x1a1a1a),
                key_util_hover: rgb(0x262626),
                key_util_active: rgb(0x404040),
                key_op: rgb(0x141414),
                key_hover: rgb(0x262626),
                key_active: rgb(0x404040),
                line: rgb(0xffffff),
                text: rgb(0xffffff),
                muted: rgb(0xffffff),
                accent: rgb(0xffff00),
                accent_fill: rgb(0xffff00),
                accent_hover: rgb(0xe6e600),
                accent_active: rgb(0xffffff),
                accent_strong: rgb(0xffff00),
                accent_strong_hover: rgb(0xe6e600),
                accent_text: rgb(0x000000),
                selected: rgb(0x262600),
                danger: rgb(0xffa0a0),
                light: false,
                high_contrast: true,
            };
        }

        let mode = if light {
            SuiteMode::Light
        } else {
            SuiteMode::Dark
        };
        let p = match suite {
            Some(file) => file.palette(SuiteApp::Calculator, mode),
            None => suite_palette(SuiteApp::Calculator, mode),
        };
        let shift_target = if light { p.text } else { 0xFFFFFF };

        if light {
            Self {
                bg: rgb(p.bg),
                bar: rgb(p.surface),
                panel: rgb(p.surface),
                key_num: rgb(p.surface),
                key_num_hover: rgb(p.surface_2),
                key_num_active: rgb(p.surface_3),
                key_util: rgb(p.surface_2),
                key_util_hover: rgb(p.surface_3),
                key_util_active: rgb(p.border_strong),
                key_op: rgb(p.surface_2),
                key_hover: rgb(p.surface_3),
                key_active: rgb(p.border_strong),
                line: rgb(p.border),
                text: rgb(p.text),
                muted: rgb(p.text_2),
                accent: rgb(p.accent_text),
                accent_fill: rgb(p.accent_fill),
                accent_hover: blend_u32(p.accent_fill, shift_target, 0.12),
                accent_active: blend_u32(p.accent_fill, shift_target, 0.22),
                accent_strong: rgb(p.signal),
                accent_strong_hover: blend_u32(p.signal, shift_target, 0.12),
                accent_text: rgb(p.on_accent),
                selected: rgba(p.accent_soft_rgba),
                danger: rgb(p.error),
                light: true,
                high_contrast: false,
            }
        } else {
            Self {
                bg: rgb(p.bg),
                bar: rgb(p.surface),
                panel: rgb(p.surface),
                key_num: rgb(p.surface_2),
                key_num_hover: rgb(p.surface_3),
                key_num_active: rgb(p.border_strong),
                key_util: rgb(p.surface_3),
                key_util_hover: rgb(p.border_strong),
                key_util_active: rgb(p.border_strong),
                key_op: rgb(p.surface),
                key_hover: rgb(p.surface_2),
                key_active: rgb(p.surface_3),
                line: rgb(p.border),
                text: rgb(p.text),
                muted: rgb(p.text_2),
                accent: rgb(p.accent_text),
                accent_fill: rgb(p.accent_fill),
                accent_hover: blend_u32(p.accent_fill, shift_target, 0.12),
                accent_active: blend_u32(p.accent_fill, shift_target, 0.22),
                accent_strong: rgb(p.signal),
                accent_strong_hover: blend_u32(p.signal, shift_target, 0.12),
                accent_text: rgb(p.on_accent),
                selected: rgba(p.accent_soft_rgba),
                danger: rgb(p.error),
                light: false,
                high_contrast: false,
            }
        }
    }

    pub fn card(self) -> Div {
        column()
            .bg(self.panel)
            .border_1()
            .border_color(self.line)
            .rounded(px(14.))
    }

    pub fn label(self, text: impl Into<gpui::SharedString>) -> Div {
        div().text_sm().text_color(self.muted).child(text.into())
    }
}

pub(super) fn pack_rgb((r, g, b): (u8, u8, u8)) -> Rgba {
    rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
}

fn unpack_rgb(c: u32) -> (u8, u8, u8) {
    (
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
    )
}

fn blend_u32(base: u32, target: u32, amount: f32) -> Rgba {
    let a = unpack_rgb(base);
    let b = unpack_rgb(target);
    let mix = |x: u8, y: u8| -> u8 {
        ((x as f32) * (1.0 - amount) + (y as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    pack_rgb((mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2)))
}

pub(super) fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub(super) fn column() -> Div {
    div().flex().flex_col()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_adapt_to_mode_and_keep_accent_text_contrasted() {
        let dark_tokens = suite_palette(SuiteApp::Calculator, SuiteMode::Dark);
        let dark = Palette::resolve(false, false, (0x00, 0x78, 0xd4), None);
        assert!(!dark.light);
        assert!(!dark.high_contrast);
        assert_eq!(dark.bg, rgb(dark_tokens.bg));
        assert_eq!(dark.accent_fill, rgb(dark_tokens.accent_fill));
        assert_eq!(dark.accent_strong, rgb(dark_tokens.signal));
        assert_eq!(dark.accent_text, rgb(dark_tokens.on_accent));
        assert_ne!(dark.accent_fill, dark.key_num);
        assert_ne!(dark.accent_fill, dark.key_util);
        assert_ne!(dark.key_num, dark.key_util);

        let light_tokens = suite_palette(SuiteApp::Calculator, SuiteMode::Light);
        let light = Palette::resolve(true, false, (0x00, 0x78, 0xd4), None);
        assert!(light.light);
        assert_eq!(light.bg, rgb(light_tokens.bg));
        assert_eq!(light.accent_strong, rgb(light_tokens.signal));
        assert_eq!(light.accent_text, rgb(light_tokens.on_accent));

        let hc = Palette::resolve(true, true, (0x00, 0x78, 0xd4), None);
        assert!(hc.high_contrast);
        assert_eq!(hc.bg, rgb(0x000000));
        assert_eq!(hc.accent, rgb(0xffff00));
        assert_eq!(hc.accent_text, rgb(0x000000));
    }
}
