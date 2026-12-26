//! Every picture in the games, drawn from shapes. All of it is our own:
//! night animals for the court cards, a feather and a red moon elsewhere.

use crate::cards::{Card, rank, red, suit, up};
use crate::gfx::*;

/// Card stock: nearly white, a touch warm.
pub const CREAM: Color = 0xFFFC_FBF7;
pub const INK: Color = 0xFF1C_1F26;
pub const RED: Color = 0xFFC8_2F2B;
pub const GOLD: Color = 0xFFF0_B93A;
pub const MOON: Color = 0xFFD2_4A35;
const NAVY: Color = 0xFF1F_3A5F;

/// A card is 100 units wide and this high.
pub const TALL: f32 = 142.0;

/// The cloths: green, blue and red, and the darker edge the bar is made of.
pub const TABLES: [(Color, Color); 3] = [(0xFF1F_6B4A, 0xFF15_4C35), (0xFF2A_4F80, 0xFF1C_375B), (0xFF8A_3331, 0xFF61_2322)];

/// One of the four suits, one unit high, around the middle.
pub fn pip(s: u8) -> Path {
    let p = Path::new();
    match s {
        0 => p
            .go(0.0, -0.5)
            .cubic(0.08, -0.28, 0.46, -0.1, 0.46, 0.14)
            .cubic(0.46, 0.38, 0.16, 0.42, 0.05, 0.23)
            .cubic(0.06, 0.36, 0.1, 0.44, 0.17, 0.5)
            .line(-0.17, 0.5)
            .cubic(-0.1, 0.44, -0.06, 0.36, -0.05, 0.23)
            .cubic(-0.16, 0.42, -0.46, 0.38, -0.46, 0.14)
            .cubic(-0.46, -0.1, -0.08, -0.28, 0.0, -0.5),
        1 => p
            .go(0.0, 0.5)
            .cubic(-0.1, 0.26, -0.48, 0.08, -0.48, -0.2)
            .cubic(-0.48, -0.52, -0.1, -0.54, 0.0, -0.26)
            .cubic(0.1, -0.54, 0.48, -0.52, 0.48, -0.2)
            .cubic(0.48, 0.08, 0.1, 0.26, 0.0, 0.5),
        2 => {
            // One outline, so that nothing shows where the leaves meet.
            p.go(-0.05, 0.14)
                .cubic(-0.16, 0.36, -0.48, 0.3, -0.48, 0.07)
                .cubic(-0.48, -0.13, -0.3, -0.2, -0.17, -0.12)
                .cubic(-0.32, -0.3, -0.2, -0.5, 0.0, -0.5)
                .cubic(0.2, -0.5, 0.32, -0.3, 0.17, -0.12)
                .cubic(0.3, -0.2, 0.48, -0.13, 0.48, 0.07)
                .cubic(0.48, 0.3, 0.16, 0.36, 0.05, 0.14)
                .cubic(0.06, 0.32, 0.1, 0.43, 0.17, 0.5)
                .line(-0.17, 0.5)
                .cubic(-0.1, 0.43, -0.06, 0.32, -0.05, 0.14)
        }
        _ => p
            .go(0.0, -0.5)
            .quad(0.13, -0.2, 0.38, 0.0)
            .quad(0.13, 0.2, 0.0, 0.5)
            .quad(-0.13, 0.2, -0.38, 0.0)
            .quad(-0.13, -0.2, 0.0, -0.5),
    }
}

/// The feather: the sign of the games. About 76 units long, tip up.
pub fn feather(c: &mut Canvas, p: Place, vane: Color, shaft: Color) {
    let p = p.scale(0.86, 1.04);
    let left = Path::new()
        .go(9.0, -38.0)
        .cubic(-11.0, -35.0, -22.0, -21.0, -23.0, -5.0)
        .line(-5.5, -11.0)
        .line(-21.5, 4.0)
        .cubic(-21.3, 6.0, -20.6, 8.0, -20.0, 9.0)
        .line(-7.5, 1.0)
        .line(-17.0, 17.0)
        .cubic(-13.0, 20.5, -9.0, 21.5, -5.0, 21.0)
        .cubic(-5.0, 0.0, -1.0, -20.0, 9.0, -38.0);
    let right = Path::new()
        .go(9.0, -38.0)
        .cubic(20.0, -26.0, 21.0, -9.0, 14.0, 3.0)
        .line(1.0, 0.0)
        .line(9.5, 10.0)
        .cubic(6.0, 16.0, 1.0, 20.0, -5.0, 21.0)
        .cubic(-5.0, 0.0, -1.0, -20.0, 9.0, -38.0);
    c.fill(&left, p, vane);
    c.fill(&right, p, mix(vane, shaft, 0.3));
    let line = Path::new()
        .go(5.0, -29.0)
        .cubic(-3.6, -10.0, -6.0, 12.0, -8.0, 42.0)
        .line(-11.4, 42.0)
        .cubic(-9.4, 10.0, -5.7, -12.0, 5.0, -29.0);
    c.fill(&line, p, shaft);
}

/// A red moon with a few craters, one unit across.
pub fn moon(c: &mut Canvas, p: Place, color: Color) {
    c.fill(&Path::new().oval(0.0, 0.0, 0.5, 0.5), p, color);
    let dark = mix(color, 0xFF00_0000, 0.18);
    for (x, y, r) in [(-0.16, -0.14, 0.12), (0.2, 0.06, 0.09), (-0.08, 0.24, 0.08), (0.12, -0.28, 0.05)] {
        c.fill(&Path::new().oval(x, y, r, r), p, dark);
    }
}

fn both(c: &mut Canvas, p: Place, color: Color, path: Path) {
    c.fill(&path, p, color);
    c.fill(&path, p.scale(-1.0, 1.0), color);
}

/// Jack: a fox.
fn fox(c: &mut Canvas, p: Place, main: Color, dark: Color) {
    let head = Path::new()
        .go(-27.0, -30.0)
        .quad(-14.0, -24.0, -9.0, -15.0)
        .quad(0.0, -18.0, 9.0, -15.0)
        .quad(14.0, -24.0, 27.0, -30.0)
        .quad(31.0, -8.0, 24.0, 4.0)
        .quad(16.0, 16.0, 0.0, 29.0)
        .quad(-16.0, 16.0, -24.0, 4.0)
        .quad(-31.0, -8.0, -27.0, -30.0);
    c.fill(&head, p, main);
    both(
        c,
        p,
        dark,
        Path::new()
            .go(23.0, -22.0)
            .quad(16.0, -18.0, 14.0, -11.0)
            .quad(20.0, -8.0, 24.0, -5.0)
            .quad(25.0, -14.0, 23.0, -22.0),
    );
    both(
        c,
        p,
        CREAM,
        Path::new()
            .go(26.0, 0.0)
            .quad(14.0, 1.0, 7.0, 9.0)
            .quad(3.0, 15.0, 0.0, 29.0)
            .quad(16.0, 16.0, 24.0, 4.0),
    );
    both(
        c,
        p,
        INK,
        Path::new().go(6.0, 1.0).quad(11.0, -5.0, 16.0, -3.0).quad(13.0, 3.0, 6.0, 1.0),
    );
    c.fill(&Path::new().oval(0.0, 26.0, 4.2, 3.4), p, INK);
    c.fill(&pip(3), p.shift(0.0, -9.0).scale(7.0, 9.0), GOLD);
}

/// Queen: an owl.
fn owl(c: &mut Canvas, p: Place, main: Color, dark: Color) {
    let body = Path::new()
        .go(-23.0, -31.0)
        .quad(-10.0, -23.0, 0.0, -23.0)
        .quad(10.0, -23.0, 23.0, -31.0)
        .cubic(29.0, -10.0, 28.0, 31.0, 0.0, 33.0)
        .cubic(-28.0, 31.0, -29.0, -10.0, -23.0, -31.0);
    c.fill(&body, p, main);
    c.fill(
        &Path::new()
            .go(-13.0, 9.0)
            .quad(0.0, 3.0, 13.0, 9.0)
            .cubic(16.0, 22.0, 8.0, 31.0, 0.0, 31.0)
            .cubic(-8.0, 31.0, -16.0, 22.0, -13.0, 9.0),
        p,
        mix(main, CREAM, 0.72),
    );
    for (x, y) in [(-6.0, 14.0), (0.0, 14.0), (6.0, 14.0), (-3.0, 20.0), (3.0, 20.0), (0.0, 26.0)] {
        c.fill(
            &Path::new()
                .go(x - 2.4, y - 1.5)
                .quad(x, y + 5.0, x + 2.4, y - 1.5)
                .quad(x, y + 1.0, x - 2.4, y - 1.5),
            p,
            main,
        );
    }
    both(
        c,
        p,
        dark,
        Path::new()
            .go(25.0, -4.0)
            .cubic(16.0, 6.0, 14.0, 20.0, 13.0, 29.0)
            .cubic(24.0, 24.0, 27.0, 10.0, 25.0, -4.0),
    );
    both(c, p, CREAM, Path::new().oval(10.0, -8.0, 10.5, 10.5));
    both(c, p, GOLD, Path::new().oval(9.5, -8.0, 7.0, 7.0));
    both(c, p, INK, Path::new().oval(9.0, -8.0, 4.0, 4.0));
    both(c, p, CREAM, Path::new().oval(7.6, -9.8, 1.3, 1.3));
    c.fill(
        &Path::new()
            .go(-3.4, -4.0)
            .line(3.4, -4.0)
            .quad(1.8, 2.0, 0.0, 5.0)
            .quad(-1.8, 2.0, -3.4, -4.0),
        p,
        0xFFC9_8A34,
    );
}

/// King: a stag with the moon between its antlers.
fn stag(c: &mut Canvas, p: Place, main: Color, dark: Color) {
    moon(c, p.shift(0.0, -22.0).scale(13.0, 13.0), GOLD);
    for pts in [
        &[(4.0, -5.0), (10.0, -13.0), (17.0, -20.0), (19.0, -29.0), (16.0, -37.0)][..],
        &[(17.0, -20.0), (25.0, -23.0), (28.0, -31.0)],
        &[(10.0, -13.0), (19.0, -12.0), (25.0, -14.0)],
    ] {
        both(c, p, dark, Path::stroke(pts, 3.4));
    }
    both(
        c,
        p,
        main,
        Path::new().go(6.0, 0.0).quad(14.0, -8.0, 25.0, -5.0).quad(19.0, 5.0, 8.0, 7.0),
    );
    let head = Path::new()
        .go(-9.0, -6.0)
        .quad(0.0, -10.0, 9.0, -6.0)
        .cubic(14.0, 2.0, 9.0, 14.0, 7.0, 26.0)
        .quad(5.0, 34.0, 0.0, 34.0)
        .quad(-5.0, 34.0, -7.0, 26.0)
        .cubic(-9.0, 14.0, -14.0, 2.0, -9.0, -6.0);
    c.fill(&head, p, main);
    c.fill(
        &Path::new()
            .go(-3.0, -7.0)
            .quad(0.0, -8.0, 3.0, -7.0)
            .quad(3.4, 8.0, 5.6, 26.0)
            .quad(0.0, 30.0, -5.6, 26.0)
            .quad(-3.4, 8.0, -3.0, -7.0),
        p,
        mix(main, CREAM, 0.72),
    );
    both(c, p, INK, Path::new().oval(7.4, 5.0, 2.3, 2.9));
    c.fill(&Path::new().oval(0.0, 29.0, 4.6, 3.4), p, INK);
}

pub fn rank_text(r: u8) -> &'static str {
    ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"][r as usize]
}

// Keys of the stamps, by what they show.
const SHADOW: u32 = 0x1_0000;
const TILE: u32 = 0x2_0000;
const SQUARE: u32 = 0x3_0000;
/// From here on, keys for pictures of whole screens' parts.
pub const PICTURE: u32 = 0x4_0000;

/// Draws a card into `r`, which lies on whole pixels. `lift` is how far it
/// is off the table, 0 to 1.
pub fn card(c: &mut Canvas, r: Rect, card: Card, lift: f32) {
    turned_card(c, r, card, lift, 1.0);
}

/// A card seen while it turns over: `open` 1 is flat, 0 stands on edge.
pub fn turned_card(c: &mut Canvas, r: Rect, card: Card, lift: f32, open: f32) {
    let u = r.w / 100.0;
    let step = (lift * 8.0).round();
    let up = step / 8.0;
    let m = (u * (8.0 + 18.0 * up)).ceil();
    if c.hides(r.grow(m)) {
        return;
    }
    let size = Rect::new(0.0, 0.0, r.w, r.h);
    let shade = c.stamp(SHADOW + step as u32, (r.w + 2.0 * m) as i32, (r.h + 2.0 * m) as i32, |c| {
        c.shadow(
            Rect { x: m, y: m, ..size },
            6.0 * u,
            u * (4.0 + 13.0 * up),
            u * (1.5 + 6.0 * up),
            0.38,
        );
    });
    let body = |c: &mut Canvas| {
        c.stamp(card as u32, r.w as i32, r.h as i32, |c| {
            card_on(c, Place::at(0.0, 0.0, 1.0).scale(u, size.h / TALL), card);
        })
    };
    if open >= 0.999 {
        c.put(shade, (r.x - m) as i32, (r.y - m) as i32, 1.0);
        if !c.hides(r) {
            let body = body(c);
            c.put(body, r.x as i32, r.y as i32, 1.0);
        }
    } else {
        let squeeze = |r: Rect| Rect::new(r.x + r.w * (1.0 - open) / 2.0, r.y, r.w * open, r.h);
        c.put_in(shade, squeeze(r.grow(m)), 1.0);
        let body = body(c);
        c.put_in(body, squeeze(r), 1.0);
    }
}

/// The card itself, 100 by [`TALL`] units, wherever `p` puts or turns it.
pub fn card_on(c: &mut Canvas, p: Place, card: Card) {
    let whole = Rect::new(0.0, 0.0, 100.0, TALL);
    c.fill(&Path::new().round(whole, 6.0), p, 0xFFC9_C6BC);
    c.fill(&Path::new().round(whole.grow(-0.7), 5.4), p, CREAM);
    if !up(card) {
        return back(c, p);
    }
    let (s, n) = (suit(card), rank(card));
    let ink = if red(card) { RED } else { INK };
    let shape = pip(s);
    if c.sees(p, Rect::new(6.0, 6.0, 60.0, 30.0)) {
        let mut x = 7.0;
        let size = if n == 9 { 30.0 } else { 33.0 };
        for ch in rank_text(n).chars() {
            let w = width(Face::Serif, size, ch.encode_utf8(&mut [0; 4]));
            c.letter(Face::Serif, ch, size, x + w / 2.0, 18.5, p, ink);
            x += w - 2.0;
        }
        c.fill(&shape, p.shift(x + 13.0, 18.5).scale(20.0, 20.0), ink);
    }
    if !c.sees(p, Rect::new(4.0, 38.0, 92.0, 102.0)) {
        return;
    }
    // Cards from ten down stand on their middle, courts on the edge.
    const MID: f32 = 89.0;
    let mut put = |x: f32, y: f32, size: f32| {
        let q = p.shift(x, y);
        let q = if y > MID + 0.1 { q.scale(1.0, -1.0) } else { q };
        c.fill(&shape, q.scale(size, size), ink);
    };
    let (l, mm, rr) = (27.0, 50.0, 73.0);
    let (t, m, b) = (54.0, MID, 124.0);
    let k = 22.0;
    match n {
        0 => {
            put(mm, m, 66.0);
            feather(c, p.shift(mm, m + 3.0).turn(0.35).scale(0.46, 0.46), CREAM, mix(ink, CREAM, 0.45));
        }
        1 => [(mm, t), (mm, b)].iter().for_each(|q| put(q.0, q.1, k)),
        2 => [(mm, t), (mm, m), (mm, b)].iter().for_each(|q| put(q.0, q.1, k)),
        3..=7 => {
            [(l, t), (rr, t), (l, b), (rr, b)].iter().for_each(|q| put(q.0, q.1, k));
            let more: &[(f32, f32)] = match n {
                3 => &[],
                4 => &[(mm, m)],
                5 => &[(l, m), (rr, m)],
                6 => &[(l, m), (rr, m), (mm, (t + m) / 2.0)],
                _ => &[(l, m), (rr, m), (mm, (t + m) / 2.0), (mm, (b + m) / 2.0)],
            };
            more.iter().for_each(|q| put(q.0, q.1, k));
        }
        8 | 9 => {
            let d = (b - t) / 3.0;
            for i in 0..4 {
                put(l, t + d * i as f32, k * 0.92);
                put(rr, t + d * i as f32, k * 0.92);
            }
            if n == 8 {
                put(mm, m, k * 0.92);
            } else {
                put(mm, t + d / 2.0, k * 0.92);
                put(mm, b - d / 2.0, k * 0.92);
            }
        }
        _ => court(c, p, s, n),
    }
}

/// A night animal in its coat; the coat's colour tells the four suits apart.
fn court(c: &mut Canvas, p: Place, s: u8, n: u8) {
    let (coat, trim) = [
        (0xFF1F_3A5F, 0xFFF0_B93A),
        (0xFFB3_2A2B, 0xFFF6_D9A8),
        (0xFF1F_5B45, 0xFFF0_B93A),
        (0xFFD9_7A1E, 0xFF7C_2F1A),
    ][s as usize];
    let dark = mix(coat, 0xFF00_0000, 0.28);
    let body = Path::new()
        .go(5.0, 131.0)
        .cubic(6.0, 114.0, 24.0, 107.0, 50.0, 106.0)
        .cubic(76.0, 107.0, 94.0, 114.0, 95.0, 131.0)
        .line(95.0, 132.0)
        .quad(95.0, 137.0, 90.0, 137.0)
        .line(10.0, 137.0)
        .quad(5.0, 137.0, 5.0, 132.0);
    c.fill(&body, p, coat);
    // Lapels, and the row of buttons between them.
    let q = p.shift(50.0, 0.0);
    both(
        c,
        q,
        dark,
        Path::new().go(6.0, 108.0).line(26.0, 109.0).line(9.0, 137.0).line(3.0, 137.0),
    );
    both(
        c,
        q,
        trim,
        Path::new().go(26.0, 109.0).line(29.5, 109.6).line(12.0, 137.0).line(9.0, 137.0),
    );
    for y in [122.0, 132.0] {
        c.fill(&Path::new().oval(0.0, y, 2.0, 2.0), q, trim);
    }
    // The ruff.
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 7.0;
        c.fill(
            &Path::new().oval(x, 110.0 - x.abs() * 0.07, 5.2, 5.6),
            q,
            if i % 2 == 0 { 0xFFFF_FFFF } else { 0xFFE4_E2DA },
        );
    }
    let warm = s % 2 == 1;
    match n {
        10 => {
            let (main, ears) = if warm {
                (0xFFE0_6A2C, 0xFF5B_2A1C)
            } else {
                (0xFF7C_8798, 0xFF2B_323E)
            };
            fox(c, q.shift(0.0, 79.0).scale(1.18, 1.12), main, ears);
        }
        11 => {
            let (main, wing) = if warm {
                (0xFFA8_5A34, 0xFF6E_3420)
            } else {
                (0xFF56_617A, 0xFF30_3950)
            };
            owl(c, q.shift(0.0, 76.0).scale(1.12, 1.06), main, wing);
        }
        _ => {
            let (main, horn) = if warm {
                (0xFFB9_7241, 0xFF5E_3620)
            } else {
                (0xFF80_7A78, 0xFF38_3536)
            };
            stag(c, q.shift(0.0, 80.0).scale(1.12, 1.02), main, horn);
        }
    }
}

/// Plumage: rows of small feathers, and one large one in the middle.
fn back(c: &mut Canvas, p: Place) {
    let field = Rect::new(5.0, 5.0, 90.0, TALL - 10.0);
    c.fill(&Path::new().round(field, 3.0), p, NAVY);
    let mut lines = Path::new();
    for row in 0..14 {
        let y = 8.0 + row as f32 * 9.0;
        let odd = row % 2;
        for col in 0..9 - odd {
            let x = 10.0 + odd as f32 * 5.0 + col as f32 * 10.0;
            if !c.sees(p, Rect::new(x - 5.0, y, 10.0, 11.0)) {
                continue;
            }
            lines = lines
                .go(x - 5.0, y)
                .cubic(x - 5.0, y + 5.5, x - 2.6, y + 8.4, x, y + 10.0)
                .cubic(x + 2.6, y + 8.4, x + 5.0, y + 5.5, x + 5.0, y)
                .line(x + 4.0, y)
                .cubic(x + 4.0, y + 4.8, x + 2.0, y + 7.3, x, y + 8.6)
                .cubic(x - 2.0, y + 7.3, x - 4.0, y + 4.8, x - 4.0, y)
                .go(x - 0.45, y + 0.5)
                .line(x - 0.45, y + 5.5)
                .line(x + 0.45, y + 5.5)
                .line(x + 0.45, y + 0.5);
        }
    }
    c.fill(&lines, p, 0xA0E9_EEF5);
    if !c.sees(p, Rect::new(25.0, 46.0, 50.0, 50.0)) {
        return;
    }
    let q = p.shift(50.0, TALL / 2.0);
    c.fill(&Path::new().oval(0.0, 0.0, 24.5, 24.5), q, CREAM);
    c.fill(&Path::new().oval(0.0, 0.0, 22.0, 22.0), q, NAVY);
    feather(c, q.shift(0.0, 1.0).turn(0.35).scale(0.5, 0.5), CREAM, 0xFF8F_A6C4);
}

/// Where a pile may lie: a quiet outline, with a sign for what goes there.
pub fn slot(c: &mut Canvas, r: Rect, sign: Option<u8>) {
    let u = r.w / 100.0;
    c.round(r, 6.0 * u, 0x2000_0000);
    let q = Place::at(r.x + r.w / 2.0, r.y + r.h / 2.0, u);
    match sign {
        Some(9) => {
            let ring = Path::new().oval(0.0, 0.0, 19.0, 19.0).hole(Path::new().oval(0.0, 0.0, 14.0, 14.0));
            c.fill(&ring, q, 0x38FF_FFFF);
        }
        Some(s) => c.fill(&pip(s), q.scale(44.0, 44.0), 0x30FF_FFFF),
        None => {}
    }
}

pub fn glow(c: &mut Canvas, r: Rect, u: f32) {
    c.frame(r.grow(3.0 * u), 9.0 * u, 3.5 * u, GOLD);
}

// ---------------------------------------------------------------- Mahjong

const GREEN: Color = 0xFF2F_7A55;
const BLUE: Color = 0xFF2F_5488;

/// How thick a tile is, as a share of its width.
pub const THICK: f32 = 0.11;

pub fn tile(c: &mut Canvas, r: Rect, t: u8, free: bool, chosen: bool, fade: f32) {
    let m = (r.w * 0.26).ceil();
    if fade <= 0.0 || c.hides(r.grow(m)) {
        return;
    }
    let key = TILE + ((t as u32) << 2) + ((free as u32) << 1) + chosen as u32;
    let s = c.stamp(key, (r.w + 2.0 * m) as i32, (r.h + 2.0 * m) as i32, |c| {
        whole_tile(c, Rect::new(m, m, r.w, r.h), t, free, chosen);
    });
    c.put(s, (r.x - m) as i32, (r.y - m) as i32, fade);
}

fn whole_tile(c: &mut Canvas, r: Rect, t: u8, free: bool, chosen: bool) {
    let u = r.w / 100.0;
    let d = THICK * r.w;
    if c.hides(Rect::new(r.x - d * 2.0, r.y - 3.0 * u, r.w + d * 3.0, r.h + d * 3.0)) {
        return;
    }
    let rad = 10.0 * u;
    c.shadow(Rect::new(r.x - d, r.y + d, r.w, r.h), rad, 10.0 * u, 3.0 * u, 0.3);
    // The body: green below, ivory on it, the face on top.
    let step = |k: f32| Rect::new(r.x - d * k, r.y + d * k, r.w, r.h);
    c.round(step(1.0), rad, 0xFF1D_3B5E);
    c.round(step(0.55), rad, 0xFFC9_C7BC);
    c.round(r, rad, 0xFFE2_E0D6);
    c.round(r.grow(-2.5 * u), rad * 0.8, if chosen { 0xFFFF_EFB0 } else { CREAM });
    face(c, Place::at(r.x, r.y, u), t);
    if !free {
        c.round(r, rad, 0x3A2A_2A22);
    }
    if chosen {
        c.frame(r.grow(1.0 * u), rad, 5.0 * u, GOLD);
    }
}

fn face(c: &mut Canvas, p: Place, t: u8) {
    let mid = (50.0, 64.0);
    match t {
        0..9 => {
            let n = "一二三四五六七八九".chars().nth(t as usize).unwrap();
            // A single stroke would fill the width; it keeps its real size.
            let size = if t == 0 { 50.0 } else { 52.0 };
            c.letter(Face::Tile, n, size, 50.0, 36.0, p, INK);
            c.letter(Face::Tile, '萬', 52.0, 50.0, 91.0, p, RED);
        }
        9 => feather(c, p.shift(52.0, 64.0).turn(0.3).scale(1.2, 1.2), GREEN, 0xFF1C_4A35),
        10..18 => {
            let rows: &[&[f32]] = match t - 8 {
                2 => &[&[50.0], &[50.0]],
                3 => &[&[50.0], &[32.0, 68.0]],
                4 => &[&[32.0, 68.0], &[32.0, 68.0]],
                5 => &[&[28.0, 72.0], &[50.0], &[28.0, 72.0]],
                6 => &[&[25.0, 50.0, 75.0], &[25.0, 50.0, 75.0]],
                7 => &[&[50.0], &[25.0, 50.0, 75.0], &[25.0, 50.0, 75.0]],
                8 => &[&[25.0, 50.0, 75.0], &[36.0, 64.0], &[25.0, 50.0, 75.0]],
                _ => &[&[25.0, 50.0, 75.0], &[25.0, 50.0, 75.0], &[25.0, 50.0, 75.0]],
            };
            let h = 100.0 / rows.len() as f32;
            for (i, row) in rows.iter().enumerate() {
                for x in *row {
                    let red = matches!((t - 8, i, *x as i32), (5, 1, _) | (7, 0, _) | (9, 1, _));
                    cane(c, p.shift(*x, 14.0 + h * (i as f32 + 0.5)), h * 0.86, if red { RED } else { GREEN });
                }
            }
        }
        18..27 => {
            let spots: &[(f32, f32)] = match t - 17 {
                1 => &[(50.0, 64.0)],
                2 => &[(50.0, 38.0), (50.0, 90.0)],
                3 => &[(25.0, 32.0), (50.0, 64.0), (75.0, 96.0)],
                4 => &[(31.0, 40.0), (69.0, 40.0), (31.0, 88.0), (69.0, 88.0)],
                5 => &[(27.0, 34.0), (73.0, 34.0), (50.0, 64.0), (27.0, 94.0), (73.0, 94.0)],
                6 => &[(31.0, 31.0), (69.0, 31.0), (31.0, 64.0), (69.0, 64.0), (31.0, 97.0), (69.0, 97.0)],
                7 => &[
                    (25.0, 24.0),
                    (50.0, 35.0),
                    (75.0, 46.0),
                    (32.0, 74.0),
                    (68.0, 74.0),
                    (32.0, 103.0),
                    (68.0, 103.0),
                ],
                8 => &[
                    (33.0, 25.0),
                    (67.0, 25.0),
                    (33.0, 51.0),
                    (67.0, 51.0),
                    (33.0, 77.0),
                    (67.0, 77.0),
                    (33.0, 103.0),
                    (67.0, 103.0),
                ],
                _ => &[
                    (24.0, 32.0),
                    (50.0, 32.0),
                    (76.0, 32.0),
                    (24.0, 64.0),
                    (50.0, 64.0),
                    (76.0, 64.0),
                    (24.0, 96.0),
                    (50.0, 96.0),
                    (76.0, 96.0),
                ],
            };
            let r = match spots.len() {
                1 => 34.0,
                2 => 22.0,
                3..=5 => 16.5,
                6 => 14.5,
                _ => 12.0,
            };
            for (i, (x, y)) in spots.iter().enumerate() {
                let color = match (spots.len(), i) {
                    (1, _) => MOON,
                    (3 | 5, _) if i == spots.len() / 2 => RED,
                    (9, 3..=5) | (7, 0..=2) => RED,
                    (_, i) if i % 2 == 0 => BLUE,
                    _ => GREEN,
                };
                let q = p.shift(*x, *y);
                if spots.len() == 1 {
                    let ring = Path::new().oval(0.0, 0.0, r, r).hole(Path::new().oval(0.0, 0.0, r - 5.0, r - 5.0));
                    c.fill(&ring, q, BLUE);
                    moon(c, q.scale(46.0, 46.0), MOON);
                } else {
                    c.fill(
                        &Path::new()
                            .oval(0.0, 0.0, r, r)
                            .hole(Path::new().oval(0.0, 0.0, r * 0.68, r * 0.68)),
                        q,
                        color,
                    );
                    c.fill(&Path::new().oval(0.0, 0.0, r * 0.34, r * 0.34), q, color);
                }
            }
        }
        27..31 => {
            let ch = ['東', '南', '西', '北'][t as usize - 27];
            c.letter(Face::Tile, ch, 78.0, mid.0, mid.1, p, INK);
        }
        31 => c.letter(Face::Tile, '中', 80.0, mid.0, mid.1, p, RED),
        32 => c.letter(Face::Tile, '發', 78.0, mid.0, mid.1, p, GREEN),
        33 => {
            let r = Rect::new(20.0, 24.0, 60.0, 80.0);
            for (k, w) in [(0.0, 5.0), (9.0, 2.5)] {
                let o = r.grow(-k);
                c.fill(&Path::new().round(o, 6.0).hole(Path::new().round(o.grow(-w), 4.0)), p, BLUE);
            }
        }
        _ => {
            let i = (t - 34) as usize;
            let ch = "梅蘭竹菊春夏秋冬".chars().nth(i).unwrap();
            let color = [0xFFC0_5A78, 0xFF7A_5AA0, GREEN, 0xFFC9_8A34, 0xFF4F_8F4A, RED, 0xFFB8_6A2C, BLUE][i];
            c.letter(Face::Tile, ch, 46.0, 50.0, 90.0, p, color);
            let q = p.shift(50.0, 38.0);
            if i < 4 {
                for k in 0..5 {
                    let a = q.turn(k as f32 * std::f32::consts::TAU / 5.0);
                    c.fill(&Path::new().oval(0.0, -12.0, 7.5, 10.0), a, mix(color, CREAM, 0.25));
                }
                c.fill(&Path::new().oval(0.0, 0.0, 5.5, 5.5), q, GOLD);
            } else {
                // A moon that waxes from spring to winter.
                let k = (i - 4) as f32;
                c.fill(&Path::new().oval(0.0, 0.0, 19.0, 19.0), q, mix(color, CREAM, 0.72));
                let e = -13.0 + k * 10.7;
                let lit = Path::new().go(0.0, -19.0).cubic(25.3, -19.0, 25.3, 19.0, 0.0, 19.0).cubic(
                    -e * 1.33,
                    19.0,
                    -e * 1.33,
                    -19.0,
                    0.0,
                    -19.0,
                );
                c.fill(&lit, q, color);
            }
        }
    }
}

fn cane(c: &mut Canvas, p: Place, h: f32, color: Color) {
    let (w, k) = (6.0, h / 2.0);
    let stick = Path::new()
        .go(-w, -k)
        .quad(0.0, -k - 2.5, w, -k)
        .quad(w * 0.45, -k * 0.5, w * 0.7, -1.5)
        .line(w * 0.7, 1.5)
        .quad(w * 0.45, k * 0.5, w, k)
        .quad(0.0, k + 2.5, -w, k)
        .quad(-w * 0.45, k * 0.5, -w * 0.7, 1.5)
        .line(-w * 0.7, -1.5)
        .quad(-w * 0.45, -k * 0.5, -w, -k);
    c.fill(&stick, p, color);
    c.fill(
        &Path::new().round(Rect::new(-w, -1.6, w * 2.0, 3.2), 1.6),
        p,
        mix(color, 0xFF00_0000, 0.3),
    );
}

// ------------------------------------------------------------------ Mines

#[derive(Clone, Copy, PartialEq)]
pub enum Square {
    Shut,
    Flag,
    /// A flag where no mine was.
    Wrong,
    Mine {
        hit: bool,
    },
    Open(usize),
}

/// Draws a square. `size` 1 fills its place; `fade` 1 is solid.
pub fn square(c: &mut Canvas, r: Rect, s: Square, size: f32, fade: f32) {
    if c.hides(r.grow(3.0 + r.w * (size - 1.0).max(0.0))) {
        return;
    }
    let key = match s {
        Square::Open(n) => n as u32,
        Square::Shut => 10,
        Square::Flag => 11,
        Square::Wrong => 12,
        Square::Mine { hit } => 13 + hit as u32,
    };
    let i = c.stamp(SQUARE + key, r.w as i32, r.h as i32 + 2, |c| {
        whole_square(c, Rect::new(0.0, 0.0, r.w, r.h), s);
    });
    if size == 1.0 {
        return c.put(i, r.x as i32, r.y as i32, fade);
    }
    let by = (1.0 - size) / 2.0;
    c.put_in(i, Rect::new(r.x + r.w * by, r.y + r.h * by, r.w * size, (r.h + 2.0) * size), fade);
}

fn whole_square(c: &mut Canvas, r: Rect, s: Square) {
    let u = r.w / 100.0;
    let p = Place::at(r.x + r.w / 2.0, r.y + r.h / 2.0, u);
    let r = r.grow(-3.5 * u);
    let rad = 11.0 * u;
    match s {
        Square::Shut | Square::Flag | Square::Wrong => {
            c.round(Rect::new(r.x, r.y + 5.0 * u, r.w, r.h), rad, 0x5000_0000);
            c.round(r, rad, 0xFFC4_C6C2);
            c.round(Rect::new(r.x, r.y, r.w, r.h - 6.0 * u), rad, 0xFFF4_F3EE);
            if !matches!(s, Square::Shut) {
                feather(c, p.shift(1.0, -2.0).turn(0.3).scale(0.92, 0.92), RED, 0xFF7A_1512);
            }
            if matches!(s, Square::Wrong) {
                for x in [-1.0, 1.0] {
                    c.fill(&Path::stroke(&[(-26.0 * x, -26.0), (26.0 * x, 26.0)], 9.0), p, INK);
                }
            }
        }
        Square::Mine { hit } => {
            c.round(r, rad, if hit { 0xFFFF_DD7A } else { 0x4000_0000 });
            moon(c, p.scale(62.0, 62.0), MOON);
        }
        Square::Open(n) => {
            c.round(r, rad, 0x3800_0000);
            if n > 0 {
                const INKS: [Color; 8] = [
                    0xFF9C_CBEB,
                    0xFFA6_DDA0,
                    0xFFFF_AE96,
                    0xFFD3_BDF5,
                    0xFFFF_D27A,
                    0xFF8F_E0D4,
                    0xFFFF_FFFF,
                    0xFFD5_D5D5,
                ];
                c.letter(Face::Sans, (b'0' + n as u8) as char, 72.0, 0.0, 0.0, p, INKS[n - 1]);
            }
        }
    }
}

/// The program's icon, 100 units across: the top card of a deck, with a
/// feather for its suit.
#[cfg(test)]
pub fn emblem(c: &mut Canvas, p: Place, small: bool) {
    let card = Rect::new(-31.0, -41.0, 62.0, 82.0);
    let shape = Path::new().round(card, 11.0);
    if small {
        // At 16 to 24 pixels only one card and a stout feather survive.
        let q = p.turn(0.12);
        c.fill(&Path::new().round(card.grow(3.0), 13.0), q.shift(-6.0, 0.0).turn(-0.2), 0xFF1D_5E43);
        c.fill(&Path::new().round(card.grow(3.0), 13.0), q.shift(5.0, 0.0), 0xFFFF_FFFF);
        return feather(c, q.shift(7.0, 1.0).turn(0.2).scale(0.98, 0.98), RED, 0xFF8E_1A18);
    }
    let last = p.shift(-9.0, 3.0).turn(-0.3);
    c.fill(&shape, last, 0xFF17_4A36);
    let second = p.shift(-3.0, 1.0).turn(-0.09);
    c.fill(&shape, second, 0xFF2A_8A62);
    let top = p.shift(6.0, -1.0).turn(0.13);
    // A thin edge, so that white stays a card on a white screen.
    c.fill(&Path::new().round(card.grow(1.6), 12.4), top, 0x6006_1F16);
    c.fill(&shape, top, 0xFFFF_FFFF);
    feather(c, top.shift(1.5, 1.0).turn(0.22).scale(0.9, 0.9), RED, 0xFF8E_1A18);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Writes sheets of all cards and tiles to look at: PLUME_SHOTS=dir.
    #[test]
    fn sheet() {
        let Ok(dir) = std::env::var("PLUME_SHOTS") else { return };
        let mut c = Canvas::new(1420, 1000);
        c.cloth(TABLES[0].0);
        for i in 0..52u8 {
            let r = Rect::new(
                12.0 + (i % 13) as f32 * 108.0,
                12.0 + (i / 13) as f32 * 150.0,
                98.0,
                98.0 * TALL / 100.0,
            );
            card(&mut c, r, i | crate::cards::UP, 0.0);
        }
        card(&mut c, Rect::new(12.0, 620.0, 220.0, 312.4), 0, 0.0);
        for (i, k) in [10u8, 13 + 11, 26 + 12, 39].into_iter().enumerate() {
            card(
                &mut c,
                Rect::new(250.0 + i as f32 * 235.0, 620.0, 220.0, 312.4),
                k | crate::cards::UP,
                0.0,
            );
        }
        emblem(&mut c, Place::at(1300.0, 720.0, 2.0), false);
        emblem(&mut c, Place::at(1240.0, 860.0, 0.48), false);
        emblem(&mut c, Place::at(1300.0, 860.0, 0.32), false);
        emblem(&mut c, Place::at(1350.0, 860.0, 0.16), true);
        write(&c, &format!("{dir}/cards.ppm"));
        let mut c = Canvas::new(1100, 620);
        c.cloth(TABLES[1].0);
        for t in 0..42u8 {
            let r = Rect::new(30.0 + (t % 9) as f32 * 90.0, 20.0 + (t / 9) as f32 * 115.0, 78.0, 100.0);
            tile(&mut c, r, t, t % 9 != 8, t == 3, 1.0);
        }
        for i in 0..12 {
            let r = Rect::new(860.0 + (i % 4) as f32 * 52.0, 30.0 + (i / 4) as f32 * 52.0, 52.0, 52.0);
            let s = match i {
                0..=7 => Square::Open(i + 1),
                8 => Square::Shut,
                9 => Square::Flag,
                10 => Square::Wrong,
                _ => Square::Mine { hit: true },
            };
            square(&mut c, r, s, 1.0, 1.0);
        }
        write(&c, &format!("{dir}/tiles.ppm"));
    }

    /// The program's icon on black and on white, which gives its edges:
    /// `tools/make_icon.py` turns these into `assets/icon.ico`.
    #[test]
    fn icon() {
        let Ok(dir) = std::env::var("PLUME_SHOTS") else { return };
        for size in [16, 20, 24, 32, 40, 48, 64, 256] {
            for (name, ground) in [("black", 0), ("white", 0xFF_FFFF)] {
                let mut c = Canvas::new(size, size);
                c.px.fill(ground);
                let s = size as f32;
                emblem(&mut c, Place::at(s / 2.0, s / 2.0, s / 100.0), size < 32);
                write(&c, &format!("{dir}/icon-{size}-{name}.ppm"));
            }
        }
    }

    pub fn write(c: &Canvas, path: &str) {
        let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
        for p in &c.px {
            out.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        std::fs::write(path, out).unwrap();
    }
}
