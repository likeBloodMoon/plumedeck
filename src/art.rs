//! Every picture in the games, drawn from shapes. All of it is our own:
//! night animals for the court cards, a feather and a red moon elsewhere.

use crate::cards::{Card, rank, red, suit, up};
use crate::gfx::*;

pub const CREAM: Color = 0xFFFB_F6EA;
pub const INK: Color = 0xFF25_2A35;
pub const RED: Color = 0xFFB8_3A2E;
pub const GOLD: Color = 0xFFE5_B45F;
pub const MOON: Color = 0xFFC2_4E3C;
const NAVY: Color = 0xFF26_3450;

/// A card is 100 units wide and this high.
pub const TALL: f32 = 142.0;

/// Tables: lit middle and dark corners.
pub const TABLES: [(Color, Color); 3] = [(0xFF2C_6455, 0xFF10_2B27), (0xFF35_4A6E, 0xFF12_1A2C), (0xFF7A_4038, 0xFF2A_1414)];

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

/// The feather: the sign of the games. About 70 units long, tip up.
pub fn feather(c: &mut Canvas, p: Place, vane: Color, shaft: Color) {
    let left = Path::new()
        .go(0.0, -34.0)
        .cubic(-15.0, -24.0, -17.0, -2.0, -11.0, 10.0)
        .line(-6.0, 7.0)
        .line(-8.0, 15.0)
        .line(-3.5, 12.0)
        .line(-3.0, 21.0)
        .line(0.0, 18.0);
    let right = Path::new()
        .go(0.0, -34.0)
        .cubic(9.0, -24.0, 14.0, -10.0, 12.0, 0.0)
        .line(6.5, -1.0)
        .line(10.5, 7.0)
        .line(5.0, 5.5)
        .line(6.5, 15.0)
        .line(0.0, 18.0);
    c.fill(&left, p, vane);
    c.fill(&right, p, mix(vane, shaft, 0.22));
    let line = Path::new()
        .go(0.0, -28.0)
        .cubic(1.4, -8.0, 1.4, 10.0, 3.4, 34.0)
        .line(1.2, 34.4)
        .cubic(-0.6, 12.0, -1.0, -8.0, 0.0, -28.0);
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

/// Draws a card into `r`. `lift` is how far it is off the table, 0 to 1.
pub fn card(c: &mut Canvas, r: Rect, card: Card, lift: f32) {
    let u = r.w / 100.0;
    if c.hides(r.grow(u * (8.0 + 14.0 * lift))) {
        return;
    }
    let rad = 7.0 * u;
    c.shadow(r, rad, u * (5.0 + 12.0 * lift), u * (1.5 + 6.0 * lift), 0.34);
    if c.hides(r) {
        return;
    }
    let p = Place::at(r.x, r.y, u);
    if !up(card) {
        return back(c, r, p, u);
    }
    c.round(r, rad, 0xFFD9_CFBA);
    c.round(Rect::new(r.x, r.y, r.w, r.h - u.min(1.5)), rad, CREAM);
    let (s, n) = (suit(card), rank(card));
    let ink = if red(card) { RED } else { INK };
    let shape = pip(s);
    for q in [p, p.shift(100.0, TALL).scale(-1.0, -1.0)] {
        let at = q.map(7.0, 9.0);
        let to = q.map(60.0, 34.0);
        let area = Rect::new(at.0.min(to.0), at.1.min(to.1), (at.0 - to.0).abs(), (at.1 - to.1).abs());
        if c.hides(area) {
            continue;
        }
        let mut x = 8.0;
        for ch in rank_text(n).chars() {
            let w = width(Face::Serif, 30.0, ch.encode_utf8(&mut [0; 4]));
            c.letter(Face::Serif, ch, 30.0, x + w / 2.0, 20.0, q, ink);
            x += w - 1.0;
        }
        c.fill(&shape, q.shift(x + 12.0, 20.5).scale(17.0, 17.0), ink);
    }
    if c.hides(Rect::new(r.x + 15.0 * u, r.y + 34.0 * u, 70.0 * u, 75.0 * u)) {
        return;
    }
    let mut put = |x: f32, y: f32, size: f32| {
        let q = p.shift(x, y);
        let q = if y > TALL / 2.0 + 0.1 { q.scale(1.0, -1.0) } else { q };
        c.fill(&shape, q.scale(size, size), ink);
    };
    let (l, mm, rr) = (30.0, 50.0, 70.0);
    let (t, m, b) = (47.5, TALL / 2.0, TALL - 47.5);
    let k = 17.5;
    match n {
        0 => {
            put(mm, m, 50.0);
            feather(c, p.shift(mm, m + 3.0).turn(0.5).scale(0.42, 0.42), CREAM, mix(ink, CREAM, 0.3));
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
                put(l, t + d * i as f32, k * 0.93);
                put(rr, t + d * i as f32, k * 0.93);
            }
            if n == 8 {
                put(mm, m, k * 0.93);
            } else {
                put(mm, t + d / 2.0, k * 0.93);
                put(mm, b - d / 2.0, k * 0.93);
            }
        }
        _ => {
            let frame = Rect::new(r.x + 17.0 * u, r.y + 35.0 * u, 66.0 * u, 73.0 * u);
            let (main, dark) = if red(card) {
                (0xFFC4_5A3E, 0xFF8E_3427)
            } else {
                (0xFF46_5272, 0xFF2A_3148)
            };
            // A tint of its own for each suit tells the courts apart.
            let tint = [0xFFE4_E6EA, 0xFFF6_DFD2, 0xFFE1_EAE0, 0xFFF7_E8C8][s as usize];
            c.round(frame, 5.0 * u, tint);
            let q = p.shift(50.0, 71.5);
            match n {
                10 => fox(c, q, main, dark),
                11 => owl(c, q.scale(0.95, 0.95), main, dark),
                _ => stag(c, q.shift(0.0, 1.0).scale(0.92, 0.92), main, dark),
            }
        }
    }
}

fn back(c: &mut Canvas, r: Rect, p: Place, u: f32) {
    let rad = 7.0 * u;
    c.round(r, rad, CREAM);
    c.round(r.grow(-4.5 * u), 4.0 * u, NAVY);
    c.frame(r.grow(-8.0 * u), 3.0 * u, 0.9 * u, alpha(GOLD, 0xB0));
    for (x, y, s) in [(22.0, 26.0, 5.0), (78.0, 32.0, 4.0), (30.0, 46.0, 3.0), (72.0, 50.0, 3.0)] {
        for q in [p, p.shift(100.0, TALL).scale(-1.0, -1.0)] {
            c.fill(&pip(3), q.shift(x, y).scale(s, s * 1.3), alpha(GOLD, 0xA0));
        }
    }
    moon(c, p.shift(50.0, TALL / 2.0).scale(46.0, 46.0), MOON);
    feather(c, p.shift(50.0, TALL / 2.0).turn(0.6), CREAM, 0xFF8C_7A63);
}

/// Where a pile may lie: a quiet outline, with a sign for what goes there.
pub fn slot(c: &mut Canvas, r: Rect, sign: Option<u8>) {
    let u = r.w / 100.0;
    c.round(r, 7.0 * u, 0x1C00_0000);
    c.frame(r, 7.0 * u, 1.6 * u, 0x38FF_FFFF);
    let q = Place::at(r.x + r.w / 2.0, r.y + r.h / 2.0, u);
    match sign {
        Some(9) => {
            let ring = Path::new().oval(0.0, 0.0, 17.0, 17.0).hole(Path::new().oval(0.0, 0.0, 13.5, 13.5));
            c.fill(&ring, q, 0x40FF_FFFF);
        }
        Some(s) => c.fill(&pip(s), q.scale(38.0, 38.0), 0x26FF_FFFF),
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

pub fn tile(c: &mut Canvas, r: Rect, t: u8, free: bool, chosen: bool) {
    let u = r.w / 100.0;
    let d = THICK * r.w;
    if c.hides(Rect::new(r.x - d * 2.0, r.y - 3.0 * u, r.w + d * 3.0, r.h + d * 3.0)) {
        return;
    }
    let rad = 10.0 * u;
    c.shadow(Rect::new(r.x - d, r.y + d, r.w, r.h), rad, 10.0 * u, 3.0 * u, 0.3);
    // The body: green below, ivory on it, the face on top.
    let step = |k: f32| Rect::new(r.x - d * k, r.y + d * k, r.w, r.h);
    c.round(step(1.0), rad, 0xFF2C_6B52);
    c.round(step(0.55), rad, 0xFFCF_C3A6);
    c.round(r, rad, 0xFFE9_DFC6);
    c.round(r.grow(-2.5 * u), rad * 0.8, if chosen { 0xFFFF_E9B8 } else { CREAM });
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
        9 => feather(c, p.shift(50.0, 64.0).turn(0.35).scale(1.35, 1.35), GREEN, 0xFF1C_4A35),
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

pub fn square(c: &mut Canvas, r: Rect, s: Square) {
    if c.hides(r.grow(2.0)) {
        return;
    }
    let u = r.w / 100.0;
    let p = Place::at(r.x + r.w / 2.0, r.y + r.h / 2.0, u);
    let r = r.grow(-3.5 * u);
    let rad = 14.0 * u;
    match s {
        Square::Shut | Square::Flag | Square::Wrong => {
            c.round(Rect::new(r.x, r.y + 5.0 * u, r.w, r.h), rad, 0x5000_0000);
            c.round(r, rad, 0xFFD8_CBAE);
            c.round(Rect::new(r.x, r.y, r.w, r.h - 6.0 * u), rad, 0xFFF1_E8D2);
            if !matches!(s, Square::Shut) {
                feather(c, p.shift(-2.0, 0.0).turn(0.35).scale(1.05, 1.05), RED, 0xFF6E_231B);
            }
            if matches!(s, Square::Wrong) {
                for x in [-1.0, 1.0] {
                    c.fill(&Path::stroke(&[(-26.0 * x, -26.0), (26.0 * x, 26.0)], 9.0), p, INK);
                }
            }
        }
        Square::Mine { hit } => {
            c.round(r, rad, if hit { 0xFFF0_C9A0 } else { 0x4000_0000 });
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

/// The sign of the program, 100 units across: a feather over a red moon.
pub fn emblem(c: &mut Canvas, p: Place) {
    c.fill(&Path::new().round(Rect::new(-50.0, -50.0, 100.0, 100.0), 23.0), p, NAVY);
    moon(c, p.scale(66.0, 66.0), MOON);
    feather(c, p.shift(-1.0, 0.0).turn(0.6).scale(1.24, 1.24), CREAM, 0xFF8C_7A63);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Writes sheets of all cards and tiles to look at: PLUME_SHOTS=dir.
    #[test]
    fn sheet() {
        let Ok(dir) = std::env::var("PLUME_SHOTS") else { return };
        let mut c = Canvas::new(1420, 1000);
        c.table(TABLES[0].0, TABLES[0].1, (0.5, 0.35));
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
        emblem(&mut c, Place::at(1300.0, 720.0, 1.6));
        emblem(&mut c, Place::at(1240.0, 850.0, 0.32));
        emblem(&mut c, Place::at(1290.0, 850.0, 0.16));
        write(&c, &format!("{dir}/cards.ppm"));
        let mut c = Canvas::new(1100, 620);
        c.table(TABLES[1].0, TABLES[1].1, (0.5, 0.35));
        for t in 0..42u8 {
            let r = Rect::new(30.0 + (t % 9) as f32 * 90.0, 20.0 + (t / 9) as f32 * 115.0, 78.0, 100.0);
            tile(&mut c, r, t, t % 9 != 8, t == 3);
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
            square(&mut c, r, s);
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
                emblem(&mut c, Place::at(s / 2.0, s / 2.0, s / 100.0));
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
