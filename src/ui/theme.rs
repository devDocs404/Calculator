use gpui::{Div, Rgba, Svg, div, prelude::*, px, rgb, svg};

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
            concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#, $content, "</svg>").as_bytes()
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
    pub fn resolve(light: bool, high_contrast: bool, accent_rgb: (u8, u8, u8)) -> Self {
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

        let (h, s, l) = rgb_to_hsl(accent_rgb);
        // Very desaturated grays keep low saturation, otherwise boost so
        // system accents remain crisp and vibrant across light and dark surfaces.
        let s_accent = if s < 0.08 { s } else { s.max(0.65) };

        if light {
            let fill_l = l.clamp(0.42, 0.50);
            let fill_rgb = hsl_to_rgb(h, s_accent, fill_l);
            let fill_hover_rgb = hsl_to_rgb(h, s_accent, (fill_l - 0.06).max(0.30));
            let fill_active_rgb = hsl_to_rgb(h, s_accent, (fill_l - 0.12).max(0.24));
            let strong_l = (fill_l - 0.03).max(0.36);
            let strong_rgb = hsl_to_rgb(h, (s_accent + 0.08).min(1.0), strong_l);
            let strong_hover_rgb =
                hsl_to_rgb(h, (s_accent + 0.08).min(1.0), (strong_l - 0.06).max(0.28));
            let accent_rgb_ui = hsl_to_rgb(h, s_accent, l.clamp(0.32, 0.44));
            let bg_rgb = blend((0xf3, 0xf4, 0xf8), accent_rgb_ui, 0.02);
            let bar_rgb = blend((0xe7, 0xea, 0xf1), accent_rgb_ui, 0.03);
            let selected_rgb = blend((0xff, 0xff, 0xff), fill_rgb, 0.16);

            Self {
                bg: pack_rgb(bg_rgb),
                bar: pack_rgb(bar_rgb),
                panel: rgb(0xffffff),
                key_num: rgb(0xffffff),
                key_num_hover: rgb(0xeef1f7),
                key_num_active: rgb(0xdbe1ec),
                key_util: rgb(0xdde2eb),
                key_util_hover: rgb(0xcfd6e3),
                key_util_active: rgb(0xbcc6d6),
                key_op: rgb(0xe8ecf3),
                key_hover: rgb(0xdbe1ec),
                key_active: rgb(0xcbd3e2),
                line: rgb(0xd5dce6),
                text: rgb(0x111318),
                muted: rgb(0x5c6575),
                accent: pack_rgb(accent_rgb_ui),
                accent_fill: pack_rgb(fill_rgb),
                accent_hover: pack_rgb(fill_hover_rgb),
                accent_active: pack_rgb(fill_active_rgb),
                accent_strong: pack_rgb(strong_rgb),
                accent_strong_hover: pack_rgb(strong_hover_rgb),
                accent_text: contrast_text(fill_rgb),
                selected: pack_rgb(selected_rgb),
                danger: rgb(0xc42b3e),
                light: true,
                high_contrast: false,
            }
        } else {
            let fill_l = l.clamp(0.42, 0.52);
            let fill_rgb = hsl_to_rgb(h, s_accent, fill_l);
            let fill_hover_rgb = hsl_to_rgb(h, s_accent, (fill_l + 0.08).min(0.66));
            let fill_active_rgb = hsl_to_rgb(h, s_accent, (fill_l + 0.16).min(0.76));
            let strong_l = (fill_l + 0.04).min(0.55);
            let strong_rgb = hsl_to_rgb(h, (s_accent + 0.08).min(1.0), strong_l);
            let strong_hover_rgb =
                hsl_to_rgb(h, (s_accent + 0.08).min(1.0), (strong_l + 0.08).min(0.68));
            let accent_rgb_ui = hsl_to_rgb(h, s_accent, l.clamp(0.64, 0.78));
            let bg_rgb = blend((0x0e, 0x10, 0x14), fill_rgb, 0.03);
            let bar_rgb = blend((0x16, 0x19, 0x20), fill_rgb, 0.04);
            let selected_rgb = blend((0x1e, 0x22, 0x2b), fill_rgb, 0.24);

            Self {
                bg: pack_rgb(bg_rgb),
                bar: pack_rgb(bar_rgb),
                panel: rgb(0x181b22),
                key_num: rgb(0x2c2f38),
                key_num_hover: rgb(0x3d414d),
                key_num_active: rgb(0x525766),
                key_util: rgb(0x464a56),
                key_util_hover: rgb(0x575c6b),
                key_util_active: rgb(0x6d7284),
                key_op: rgb(0x1e212a),
                key_hover: rgb(0x2c303c),
                key_active: rgb(0x3f4556),
                line: rgb(0x2a2e39),
                text: rgb(0xffffff),
                muted: rgb(0x9aa3b2),
                accent: pack_rgb(accent_rgb_ui),
                accent_fill: pack_rgb(fill_rgb),
                accent_hover: pack_rgb(fill_hover_rgb),
                accent_active: pack_rgb(fill_active_rgb),
                accent_strong: pack_rgb(strong_rgb),
                accent_strong_hover: pack_rgb(strong_hover_rgb),
                accent_text: contrast_text(fill_rgb),
                selected: pack_rgb(selected_rgb),
                danger: rgb(0xff6b7a),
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

fn blend(base: (u8, u8, u8), tint: (u8, u8, u8), amount: f32) -> (u8, u8, u8) {
    let mix = |a: u8, b: u8| -> u8 {
        ((a as f32) * (1.0 - amount) + (b as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (
        mix(base.0, tint.0),
        mix(base.1, tint.1),
        mix(base.2, tint.2),
    )
}

fn relative_luminance((r, g, b): (u8, u8, u8)) -> f32 {
    let channel = |v: u8| -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

fn contrast_text(bg: (u8, u8, u8)) -> Rgba {
    let lum = relative_luminance(bg);
    let white_ratio = 1.05 / (lum + 0.05);
    let dark_lum = relative_luminance((0x0e, 0x11, 0x16));
    let dark_ratio = (lum + 0.05) / (dark_lum + 0.05);
    if white_ratio >= dark_ratio {
        rgb(0xffffff)
    } else {
        rgb(0x0e1116)
    }
}

fn rgb_to_hsl((r, g, b): (u8, u8, u8)) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - r).abs() < 1e-6 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h /= 6.0;
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    if s <= 1e-6 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| -> u8 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let c = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (c * 255.0).round().clamp(0.0, 255.0) as u8
    };
    (hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0))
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
        let dark = Palette::resolve(false, false, (0x00, 0x78, 0xd4));
        assert!(!dark.light);
        assert!(!dark.high_contrast);
        assert_eq!(dark.accent_text, rgb(0xffffff));

        let bright_amber = Palette::resolve(false, false, (0xff, 0xd5, 0x00));
        assert_eq!(bright_amber.accent_text, rgb(0x0e1116));

        let light = Palette::resolve(true, false, (0x00, 0x78, 0xd4));
        assert!(light.light);
        assert_eq!(light.accent_text, rgb(0xffffff));

        let hc = Palette::resolve(true, true, (0x00, 0x78, 0xd4));
        assert!(hc.high_contrast);
        assert_eq!(hc.bg, rgb(0x000000));
        assert_eq!(hc.accent, rgb(0xffff00));
        assert_eq!(hc.accent_text, rgb(0x000000));

        let orange = Palette::resolve(false, false, (0xff, 0x95, 0x00));
        assert_ne!(orange.accent_fill, orange.key_num);
        assert_ne!(orange.accent_fill, orange.key_util);
        assert_ne!(orange.key_num, orange.key_util);
    }
}
