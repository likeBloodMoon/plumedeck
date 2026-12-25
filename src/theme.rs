//! The design system: every colour, size and time the screens may use.
//! `docs/design.md` says why. Pictures of cards and tiles live in `art.rs`.

use crate::gfx::{Color, Face};

// Spacing: steps of four, times the screen's scale.
pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S6: f32 = 24.0;
pub const S8: f32 = 32.0;

// Corners.
pub const R_CONTROL: f32 = 9.0;
pub const R_PANEL: f32 = 18.0;

/// Height of anything that can be pressed, and of the bar that holds it.
pub const CONTROL: f32 = 36.0;
pub const BAR: f32 = 60.0;

/// A text style: the face and the size.
pub type Style = (Face, f32);
pub const DISPLAY: Style = (Face::Serif, 46.0);
pub const TITLE: Style = (Face::Serif, 32.0);
pub const HEADING: Style = (Face::Serif, 20.0);
pub const BODY: Style = (Face::Sans, 16.0);
pub const LABEL: Style = (Face::Sans, 14.5);
pub const SMALL: Style = (Face::Sans, 13.0);

// Colours on the table.
pub const TEXT: Color = 0xFFFB_F6EA;
/// Quieter text; still readable on the lightest table.
pub const TEXT2: Color = 0xFFDC_DDD0;
/// A quiet button has no fill until the mouse is on it.
pub const FILL_HOVER: Color = 0x34FF_FFFF;
pub const FILL_PRESS: Color = 0x14FF_FFFF;
pub const FILL_CHOSEN: Color = 0x38FF_FFFF;
pub const LINE: Color = 0x30FF_FFFF;
pub const BAR_FILL: Color = 0x4C00_0000;
pub const PANEL: Color = 0x4000_0000;
pub const PANEL_HOVER: Color = 0x6000_0000;
/// The one strong button on a screen, the chosen option, and focus.
pub const ACCENT: Color = 0xFFE5_B45F;
pub const ACCENT_HOVER: Color = 0xFFF0_C67C;
pub const ON_ACCENT: Color = 0xFF2A_2114;
/// A sheet that lies over everything.
pub const SHEET: Color = 0xFFFB_F6EA;
pub const ON_SHEET: Color = 0xFF25_2A35;
pub const ON_SHEET2: Color = 0xFF5A_5D66;
pub const SHEET_FILL: Color = 0x1200_0000;
pub const SHEET_FILL_HOVER: Color = 0x2400_0000;
pub const SCRIM: Color = 0x6000_0000;
pub const PANEL_LINE: Color = 0x1CFF_FFFF;
pub const PANEL_LINE_HOVER: Color = 0x60FF_FFFF;
pub const TOAST: Color = 0xF01B_1F28;

// Motion, in milliseconds. Nothing moves unless a card does.
pub const MOVE: u32 = 170;
pub const QUICK: u32 = 90;
pub const STAGGER: u32 = 26;
pub const TOAST_TIME: u32 = 4500;
pub const HINT_TIME: u32 = 2400;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::TABLES;
    use crate::gfx::{alpha, mix};

    fn light(c: Color) -> f32 {
        let ch = |s: u32| {
            let v = ((c >> s) & 255) as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
    }
    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (light(a) + 0.05, light(b) + 0.05);
        a.max(b) / a.min(b)
    }
    fn over(top: Color, under: Color) -> Color {
        mix(under, alpha(top, 255), (top >> 24) as f32 / 255.0)
    }

    /// WCAG AA, on the lightest place of every table.
    #[test]
    fn all_text_can_be_read() {
        for (table, _) in TABLES {
            let bar = over(BAR_FILL, table);
            let panel = over(PANEL, table);
            for (text, on) in [
                (TEXT, table),
                (TEXT2, table),
                (TEXT, over(FILL_HOVER, bar)),
                (TEXT2, bar),
                (TEXT, panel),
                (TEXT2, panel),
                (TEXT2, over(PANEL_HOVER, table)),
                (TEXT, over(TOAST, table)),
            ] {
                assert!(contrast(text, on) >= 4.5, "{text:x} on {on:x}: {}", contrast(text, on));
            }
            assert!(contrast(ACCENT, table) >= 3.0, "focus must stand out");
        }
        for (text, on) in [
            (ON_ACCENT, ACCENT),
            (ON_ACCENT, ACCENT_HOVER),
            (ON_SHEET, SHEET),
            (ON_SHEET2, SHEET),
            (crate::art::RED, crate::art::CREAM),
        ] {
            assert!(contrast(text, on) >= 4.5, "{text:x} on {on:x}");
        }
    }
}
