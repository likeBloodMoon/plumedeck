//! The design system: every colour, size and time the screens may use.
//! `docs/design.md` says why. Pictures of cards and tiles live in `art.rs`.

use crate::gfx::{Color, Face};

// Spacing: steps of four, times the screen's scale.
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S6: f32 = 24.0;
pub const S8: f32 = 32.0;

// Corners. Paper is cut nearly square; only what the hand presses is round.
pub const R_PAPER: f32 = 6.0;

/// The one bar: title bar and tools together. What it holds fills its height.
pub const BAR: f32 = 48.0;
/// Windows' own width for minimise, maximise and close.
pub const CAPTION: f32 = 46.0;
/// A line of the start menu.
pub const ROW: f32 = 58.0;
/// A button on paper.
pub const CONTROL: f32 = 40.0;

/// A text style: the face and the size.
pub type Style = (Face, f32);
pub const DISPLAY: Style = (Face::Serif, 54.0);
pub const TITLE: Style = (Face::Serif, 30.0);
pub const NAME: Style = (Face::Serif, 25.0);
pub const HEADING: Style = (Face::Serif, 17.0);
pub const BODY: Style = (Face::Sans, 16.0);
pub const LABEL: Style = (Face::Sans, 14.5);

// On the cloth and on the bar.
pub const TEXT: Color = 0xFFFF_FFFF;
/// Quieter text; still readable on every cloth.
pub const TEXT2: Color = 0xFFDD_E4DD;
pub const OFF: Color = 0x70FF_FFFF;
pub const LINE: Color = 0x30FF_FFFF;
pub const HOVER: Color = 0x1EFF_FFFF;
pub const PRESS: Color = 0x10FF_FFFF;
/// Marks one thing: what is chosen, what has focus, what a hint means.
pub const MARK: Color = 0xFFFF_D34E;
pub const CLOSE: Color = 0xFFC4_2B1C;

// On paper: notes and results.
pub const PAPER: Color = 0xFFFC_FBF7;
pub const ON_PAPER: Color = 0xFF1C_1F26;
pub const ON_PAPER2: Color = 0xFF5B_5E66;
pub const PAPER_LINE: Color = 0x241C_1F26;
pub const INK_HOVER: Color = 0xFF39_3E4A;
pub const PAPER_HOVER: Color = 0x141C_1F26;

// Motion, in milliseconds. Everything starts quickly and lands gently, and
// nothing moves unless you moved it. With animations off in Windows, all of
// it happens at once.
/// A card's way; far ones take a little longer.
pub const MOVE: u32 = 190;
pub const DEAL: u32 = 260;
/// Cards that go home by themselves at the end.
pub const FINISH: u32 = 130;
/// Between one card and the next.
pub const STAGGER: u32 = 30;
/// Small answers: a card lifts, a button lights up.
pub const QUICK: u32 = 110;
/// A square of Mines opens.
pub const OPEN: u32 = 190;
/// A tile is laid, and the next one after it; a pair meets and leaves.
pub const LAY: u32 = 280;
pub const LAY_GAP: u64 = 4;
pub const LEAVE: u32 = 360;
/// The start menu changes its picture.
pub const SHOW: u32 = 300;
/// A note comes up; the result comes in.
pub const POP: u32 = 240;
pub const SHEET_TIME: u32 = 380;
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

    /// WCAG AA, on every cloth and on its bar.
    #[test]
    fn all_text_can_be_read() {
        for (cloth, bar) in TABLES {
            for (text, on) in [(TEXT, cloth), (TEXT2, cloth), (TEXT, over(HOVER, bar)), (TEXT2, bar), (TEXT, CLOSE)] {
                assert!(contrast(text, on) >= 4.5, "{text:x} on {on:x}: {}", contrast(text, on));
            }
            assert!(contrast(MARK, cloth) >= 3.0, "the mark must stand out");
        }
        for (text, on) in [
            (ON_PAPER, PAPER),
            (ON_PAPER2, PAPER),
            (PAPER, INK_HOVER),
            (crate::art::RED, crate::art::CREAM),
        ] {
            assert!(contrast(text, on) >= 4.5, "{text:x} on {on:x}");
        }
    }
}
