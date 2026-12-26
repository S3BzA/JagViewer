//! Colours, fonts and text styles of the window, in a dark and a light version.

use crate::settings::Settings;
use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, vec2};
use std::cell::Cell;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub light: bool,
    /// Behind the car and the tables.
    pub back: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub hovered: Color32,
    pub pressed: Color32,
    pub striped: Color32,
    pub edge: Color32,
    pub text: Color32,
    pub quiet: Color32,
    /// Parts joined to the selected one, and small notes that matter.
    pub gold: Color32,
    /// The selected part.
    pub signal: Color32,
    pub alert: Color32,
    /// Behind a selected row.
    pub select: Color32,
}

/// Dark text for use on the mid-toned progress colours, whatever the theme.
pub const INK: Color32 = Color32::from_rgb(16, 22, 20);

const DARK: Palette = Palette {
    light: false,
    back: Color32::from_rgb(16, 22, 20),
    panel: Color32::from_rgb(25, 32, 29),
    raised: Color32::from_rgb(37, 46, 42),
    hovered: Color32::from_rgb(52, 64, 58),
    pressed: Color32::from_rgb(66, 80, 73),
    striped: Color32::from_rgb(29, 37, 34),
    edge: Color32::from_rgb(52, 63, 58),
    text: Color32::from_rgb(222, 222, 208),
    quiet: Color32::from_rgb(150, 160, 150),
    gold: Color32::from_rgb(232, 194, 90),
    signal: Color32::from_rgb(255, 98, 62),
    alert: Color32::from_rgb(92, 42, 30),
    select: Color32::from_rgb(92, 42, 30),
};

const LIGHT: Palette = Palette {
    light: true,
    back: Color32::from_rgb(231, 236, 234),
    panel: Color32::from_rgb(247, 249, 248),
    raised: Color32::from_rgb(221, 228, 225),
    hovered: Color32::from_rgb(205, 215, 211),
    pressed: Color32::from_rgb(187, 200, 195),
    striped: Color32::from_rgb(223, 229, 227),
    edge: Color32::from_rgb(192, 202, 198),
    text: Color32::from_rgb(24, 32, 29),
    quiet: Color32::from_rgb(82, 94, 89),
    gold: Color32::from_rgb(138, 92, 0),
    signal: Color32::from_rgb(208, 52, 16),
    alert: Color32::from_rgb(250, 220, 210),
    select: Color32::from_rgb(232, 200, 190),
};

thread_local!(static NOW: Cell<Palette> = const { Cell::new(DARK) });

/// The colours in use.
pub fn pal() -> Palette {
    NOW.get()
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// WCAG contrast ratio, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let f = |v: u8| {
            let v = v as f32 / 255.;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Move `c` towards `to` only as far as it takes to stand out from `against`.
fn until(c: Color32, to: Color32, against: Color32, least: f32) -> Color32 {
    (0..=20).map(|i| mix(c, to, i as f32 / 20.)).find(|&c| contrast(c, against) >= least).unwrap_or(to)
}

/// The nearest shade of a colour that can be seen as a line behind the car, so black paint
/// still shows on the dark theme and white on the light one.
pub fn line_shade(c: [u8; 3]) -> Color32 {
    let p = pal();
    until(rgb(c), if p.light { Color32::BLACK } else { Color32::WHITE }, p.back, 3.)
}

/// The nearest shade of a colour that can be read as text on a panel.
pub fn ink(c: [u8; 3]) -> Color32 {
    let p = pal();
    until(rgb(c), if p.light { Color32::BLACK } else { Color32::WHITE }, p.panel, 4.5)
}

pub fn palette(light: bool, accent: [u8; 3]) -> Palette {
    let mut p = if light { LIGHT } else { DARK };
    // Off the panel far enough to see, then back towards it if the text on top needs it.
    let seen = until(rgb(accent), p.text, p.panel, 1.35);
    p.select = until(seen, p.panel, p.quiet, 4.);
    p
}

pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading".into()))
}

pub fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
    let default = fonts.families[&FontFamily::Proportional].clone();
    let mut head = default.clone();
    for (name, file, family) in [("body", "segoeui.ttf", None), ("head", "bahnschrift.ttf", Some(&mut head))] {
        if let Ok(data) = std::fs::read(format!("{dir}{file}")) {
            // Bahnschrift sits high on its line next to Segoe UI.
            let tweak = egui::FontTweak { y_offset_factor: if name == "head" { 0.09 } else { 0. }, ..Default::default() };
            fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_owned(data).tweak(tweak)));
            family.unwrap_or(fonts.families.get_mut(&FontFamily::Proportional).unwrap()).insert(0, name.into());
        }
    }
    fonts.families.insert(FontFamily::Name("heading".into()), head);
    ctx.set_fonts(fonts);
}

/// Put the chosen theme, accent and text size to use.
pub fn apply(ctx: &egui::Context, s: &Settings, paint: Option<[u8; 3]>) {
    let p = palette(s.light, s.accent.rgb(paint));
    NOW.set(p);
    ctx.set_theme(if p.light { egui::Theme::Light } else { egui::Theme::Dark });
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if p.light { egui::SystemTheme::Light } else { egui::SystemTheme::Dark }));
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let zoom = s.size as f32 / 100.;
    ctx.set_zoom_factor(zoom);
    // Bigger text needs a wider window, but the height still has to fit a small laptop.
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(940., 600. / zoom.max(1.))));
    ctx.all_styles_mut(|s| {
        use egui::TextStyle::*;
        s.text_styles = [
            (Small, FontId::proportional(12.)),
            (Body, FontId::proportional(14.5)),
            (Button, FontId::proportional(14.)),
            (Heading, heading(22.)),
            (Monospace, FontId::monospace(13.)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(10., 5.);
        s.spacing.interact_size.y = 26.;
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        let v = &mut s.visuals;
        *v = if p.light { egui::Visuals::light() } else { egui::Visuals::dark() };
        v.panel_fill = p.panel;
        v.window_fill = p.panel;
        v.window_stroke = Stroke::new(1., p.edge);
        v.extreme_bg_color = if p.light { Color32::WHITE } else { p.back };
        v.faint_bg_color = p.striped;
        v.selection.bg_fill = p.select;
        v.selection.stroke = Stroke::new(1., p.text);
        v.hyperlink_color = p.gold;
        let strong = if p.light { Color32::BLACK } else { Color32::WHITE };
        for (w, fill, text) in [
            (&mut v.widgets.noninteractive, p.panel, p.text),
            (&mut v.widgets.inactive, p.raised, p.text),
            (&mut v.widgets.hovered, p.hovered, strong),
            (&mut v.widgets.active, p.pressed, strong),
            (&mut v.widgets.open, p.raised, p.text),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.fg_stroke = Stroke::new(1., text);
            w.bg_stroke = Stroke::NONE;
            w.corner_radius = CornerRadius::same(4);
            w.expansion = 0.;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1., p.edge);
        v.widgets.hovered.bg_stroke = Stroke::new(1., p.edge);
    });
}
