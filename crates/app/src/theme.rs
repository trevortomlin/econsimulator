//! Colors shared by the map and the charts.

use egui_macroquad::egui::Color32;
use macroquad::prelude::Color;

/// Series colors for branches, in a fixed order that stays distinguishable for color-blind readers.
const SERIES: [Color32; 8] = [
    Color32::from_rgb(0x33, 0x8c, 0xed),
    Color32::from_rgb(0xe7, 0x66, 0x24),
    Color32::from_rgb(0x00, 0xa8, 0x88),
    Color32::from_rgb(0xd2, 0x8e, 0x05),
    Color32::from_rgb(0xe2, 0x4d, 0x8b),
    Color32::from_rgb(0x0a, 0xac, 0x23),
    Color32::from_rgb(0x98, 0x87, 0xef),
    Color32::from_rgb(0xeb, 0x62, 0x63),
];

/// Branches past the eighth are gray, because a repeated hue would read as the same branch.
pub fn series(i: usize) -> Color32 {
    SERIES.get(i).copied().unwrap_or(TEXT_DIM)
}

pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9c, 0x9c, 0x9c);
pub const WARN: Color32 = Color32::from_rgb(0xfb, 0xb3, 0x15);
pub const PANEL: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);

/// Map colors for nations. Names on the map carry identity, color only separates neighbors.
pub const NATIONS: [u32; 24] = [
    0x4f86c6, 0xc9793f, 0x4aa58c, 0xb99537, 0xb8608a, 0x6a9e4b, 0x8878c9, 0xc26060, 0x5fa9bd,
    0x9a7b57, 0x7d9c86, 0xa66fb0, 0xa3a24a, 0x6078a8, 0xc48b7a, 0x708c5a, 0x3f7f8f, 0xd0a05a,
    0x9c5a78, 0x86b07a, 0x6f6ab0, 0xb5564a, 0x7fb3a6, 0x8d8f9f,
];

pub fn rgb(x: u32) -> Color {
    Color::from_rgba((x >> 16) as u8, (x >> 8) as u8, x as u8, 255)
}

pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

/// One-hue scale for magnitudes on a dark surface. Low values recede, high values are bright.
pub fn scale(t: f32) -> Color {
    const STEPS: [u32; 6] = [0x14263c, 0x0f4a96, 0x2370cd, 0x519ced, 0x9dc8f7, 0xe4f0fe];
    let x = t.clamp(0.0, 1.0) * (STEPS.len() - 1) as f32;
    let i = (x as usize).min(STEPS.len() - 2);
    blend(rgb(STEPS[i]), rgb(STEPS[i + 1]), x - i as f32)
}
