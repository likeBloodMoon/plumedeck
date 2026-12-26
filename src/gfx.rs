//! Drawing into plain memory: filled shapes with smooth edges, soft shadows
//! and text. No graphics card, no system fonts, so it looks the same on
//! every PC and can be tested on any of them.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn grow(&self, by: f32) -> Self {
        Self::new(self.x - by, self.y - by, self.w + by * 2.0, self.h + by * 2.0)
    }
    pub fn union(&self, o: &Self) -> Self {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        let r = (self.x + self.w).max(o.x + o.w);
        let b = (self.y + self.h).max(o.y + o.h);
        Self::new(x, y, r - x, b - y)
    }
    pub fn overlap(&self, o: &Self) -> f32 {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        w.max(0.0) * h.max(0.0)
    }
    pub fn mid(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// 0xAARRGGBB.
pub type Color = u32;

pub const fn alpha(c: Color, a: u8) -> Color {
    (c & 0x00FF_FFFF) | ((a as u32) << 24)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = (t.clamp(0.0, 1.0) * 256.0) as u32;
    let ch = |s: u32| (((a >> s) & 255) * (256 - t) + ((b >> s) & 255) * t) >> 8;
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Moves, sizes and turns what is drawn.
#[derive(Clone, Copy)]
pub struct Place {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    x: f32,
    y: f32,
}

impl Place {
    pub const fn at(x: f32, y: f32, scale: f32) -> Self {
        Self {
            a: scale,
            b: 0.0,
            c: 0.0,
            d: scale,
            x,
            y,
        }
    }
    /// This place, with `o` drawn inside it.
    pub fn then(&self, o: Place) -> Self {
        let (x, y) = self.map(o.x, o.y);
        Self {
            a: self.a * o.a + self.c * o.b,
            b: self.b * o.a + self.d * o.b,
            c: self.a * o.c + self.c * o.d,
            d: self.b * o.c + self.d * o.d,
            x,
            y,
        }
    }
    pub fn shift(&self, x: f32, y: f32) -> Self {
        self.then(Place::at(x, y, 1.0))
    }
    pub fn scale(&self, sx: f32, sy: f32) -> Self {
        self.then(Place {
            a: sx,
            b: 0.0,
            c: 0.0,
            d: sy,
            x: 0.0,
            y: 0.0,
        })
    }
    pub fn turn(&self, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        self.then(Place {
            a: c,
            b: s,
            c: -s,
            d: c,
            x: 0.0,
            y: 0.0,
        })
    }
    pub fn map(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.x, self.b * x + self.d * y + self.y)
    }
}

/// An outline made of straight lines; curves are cut up as they are added.
#[derive(Default, Clone)]
pub struct Path {
    pts: Vec<(f32, f32)>,
    /// Where each closed shape ends in `pts`.
    ends: Vec<usize>,
}

impl Path {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn go(mut self, x: f32, y: f32) -> Self {
        self.close();
        self.pts.push((x, y));
        self
    }
    fn close(&mut self) {
        if self.pts.len() > self.ends.last().copied().unwrap_or(0) {
            self.ends.push(self.pts.len());
        }
    }
    pub fn line(mut self, x: f32, y: f32) -> Self {
        self.pts.push((x, y));
        self
    }
    pub fn quad(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        let (x0, y0) = *self.pts.last().unwrap();
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            let at = |a: f32, b: f32, c: f32| u * u * a + 2.0 * u * t * b + t * t * c;
            self.pts.push((at(x0, cx, x), at(y0, cy, y)));
        }
        self
    }
    pub fn cubic(mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) -> Self {
        let (x0, y0) = *self.pts.last().unwrap();
        for i in 1..=12 {
            let t = i as f32 / 12.0;
            let u = 1.0 - t;
            let at = |p: f32, a: f32, b: f32, q: f32| u * u * u * p + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * q;
            self.pts.push((at(x0, ax, bx, x), at(y0, ay, by, y)));
        }
        self
    }
    pub fn oval(self, x: f32, y: f32, rx: f32, ry: f32) -> Self {
        let k = 0.5523;
        self.go(x + rx, y)
            .cubic(x + rx, y + ry * k, x + rx * k, y + ry, x, y + ry)
            .cubic(x - rx * k, y + ry, x - rx, y + ry * k, x - rx, y)
            .cubic(x - rx, y - ry * k, x - rx * k, y - ry, x, y - ry)
            .cubic(x + rx * k, y - ry, x + rx, y - ry * k, x + rx, y)
    }
    pub fn round(self, r: Rect, rad: f32) -> Self {
        let (x, y, w, h) = (r.x, r.y, r.w, r.h);
        let k = rad.min(w / 2.0).min(h / 2.0);
        // How far a true quarter circle's handles stay from the corner.
        let c = k * 0.4477;
        let (r, b) = (x + w, y + h);
        self.go(x + k, y)
            .line(r - k, y)
            .cubic(r - c, y, r, y + c, r, y + k)
            .line(r, b - k)
            .cubic(r, b - c, r - c, b, r - k, b)
            .line(x + k, b)
            .cubic(x + c, b, x, b - c, x, b - k)
            .line(x, y + k)
            .cubic(x, y + c, x + c, y, x + k, y)
    }
    /// The other way round, so that it cuts a hole.
    pub fn hole(mut self, inner: Path) -> Self {
        self.close();
        let mut inner = inner;
        inner.close();
        let mut from = 0;
        for end in inner.ends {
            self.pts.extend(inner.pts[from..end].iter().rev());
            self.ends.push(self.pts.len());
            from = end;
        }
        self
    }
    /// A line of even width along points.
    pub fn stroke(pts: &[(f32, f32)], width: f32) -> Self {
        let mut p = Path::new();
        let r = width / 2.0;
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let len = (x1 - x0).hypot(y1 - y0).max(1e-4);
            let (nx, ny) = ((y1 - y0) / len * r, (x0 - x1) / len * r);
            p = p
                .go(x0 + nx, y0 + ny)
                .line(x1 + nx, y1 + ny)
                .line(x1 - nx, y1 - ny)
                .line(x0 - nx, y0 - ny);
        }
        for (x, y) in pts {
            p = p.round(Rect::new(x - r, y - r, width, width), r);
        }
        p
    }
}

/// A picture of `w` by `h`, of which `px` holds only the part being drawn.
/// So a window of any size needs little memory.
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// Left, top, right, bottom of that part.
    pub part: [i32; 4],
    clip: [i32; 4],
    acc: Vec<f32>,
    weave: (Color, Vec<u32>),
    stamps: Vec<Stamp>,
    turn: u32,
}

struct Stamp {
    key: u32,
    w: i32,
    h: i32,
    /// Colours already dimmed by how solid they are, which is the top byte.
    px: Vec<u32>,
    /// Per row, where its longest solid or empty run starts and ends.
    runs: Vec<(u16, u16)>,
    used: u32,
}

/// The most pixels all stamps together may hold: 24 MB. Only a window that
/// fills a large screen gets near it, and at rest all of it goes back.
const STAMPS: usize = 6 << 20;

/// The longest run of pixels that are all solid, or all empty.
fn longest(row: &[u32]) -> (u16, u16) {
    let kind = |p: u32| if p >> 24 == 255 { 1 } else { (p == 0) as u8 * 2 };
    let (mut best, mut from) = ((0, 0), 0);
    for i in 1..=row.len() {
        if i == row.len() || kind(row[i]) != kind(row[from]) {
            if kind(row[from]) != 0 && i - from > best.1 - best.0 {
                best = (from, i);
            }
            from = i;
        }
    }
    (best.0 as u16, best.1 as u16)
}

/// Every part of a dimmed colour times `k` / 256.
fn dim(p: u32, k: u32) -> u32 {
    let rb = (((p & 0xFF_00FF) * k) >> 8) & 0xFF_00FF;
    let ag = (((p >> 8) & 0xFF_00FF) * k) & 0xFF00_FF00;
    rb | ag
}
fn blur(a: u32, b: u32, t: u32) -> u32 {
    dim(a, 256 - t) + dim(b, t)
}
/// Lays a dimmed colour over a pixel.
#[inline(always)]
fn lay(d: &mut u32, p: u32) {
    let a = p >> 24;
    if a == 255 {
        *d = p & 0xFF_FFFF;
    } else if a > 0 {
        *d = (p & 0xFF_FFFF) + (dim(*d, 256 - a - (a >> 7)) & 0xFF_FFFF);
    }
}

/// Pixels in the largest piece drawn at once.
pub const BLOCK: usize = 320_000;

fn blend(dst: &mut u32, c: Color, a: u32) {
    // a is 0..=256
    if a >= 256 {
        *dst = c & 0x00FF_FFFF;
        return;
    }
    let d = *dst;
    let rb = ((d & 0xFF00FF) * (256 - a) + (c & 0xFF00FF) * a) >> 8;
    let g = ((d & 0x00FF00) * (256 - a) + (c & 0x00FF00) * a) >> 8;
    *dst = (rb & 0xFF00FF) | (g & 0x00FF00);
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            px: vec![0; (w * h) as usize],
            part: [0, 0, w, h],
            clip: [0, 0, w, h],
            acc: Vec::new(),
            weave: (0, Vec::new()),
            stamps: Vec::new(),
            turn: 0,
        }
    }

    /// Gives back all memory but the canvas itself.
    pub fn rest(&mut self) {
        *self = Self::new(0, 0);
    }

    /// Goes on to another part of the same picture, in the same memory.
    pub fn turn_to(&mut self, w: i32, h: i32, part: [i32; 4]) {
        (self.w, self.h, self.part, self.clip) = (w, h, part, part);
        self.px.clear();
        // Always one size, so that it is a large block (see memory.rs) and
        // leaves no holes in the heap.
        self.px.reserve_exact(BLOCK);
        self.acc.reserve_exact(BLOCK / 2);
        self.px.resize(((part[2] - part[0]) * (part[3] - part[1])) as usize, 0);
    }

    fn at(&self, x: i32, y: i32) -> usize {
        ((y - self.part[1]) * (self.part[2] - self.part[0]) + x - self.part[0]) as usize
    }

    /// Draws only inside `r` until the clip it returns is put back.
    pub fn clip(&mut self, r: Rect) -> [i32; 4] {
        let old = self.clip;
        self.clip = [
            old[0].max(r.x.floor() as i32),
            old[1].max(r.y.floor() as i32),
            old[2].min((r.x + r.w).ceil() as i32),
            old[3].min((r.y + r.h).ceil() as i32),
        ];
        old
    }
    pub fn unclip(&mut self, old: [i32; 4]) {
        self.clip = old;
    }
    /// Whether nothing of `r` would show.
    pub fn hides(&self, r: Rect) -> bool {
        let c = self.clip;
        c[0] >= c[2] || c[1] >= c[3] || r.x >= c[2] as f32 || r.y >= c[3] as f32 || r.x + r.w <= c[0] as f32 || r.y + r.h <= c[1] as f32
    }

    /// Whether any of `r`, placed by `p`, would show.
    pub fn sees(&self, p: Place, r: Rect) -> bool {
        let all = [(r.x, r.y), (r.x + r.w, r.y), (r.x, r.y + r.h), (r.x + r.w, r.y + r.h)].map(|(x, y)| p.map(x, y));
        let (mut lo, mut hi) = (all[0], all[0]);
        for q in all {
            lo = (lo.0.min(q.0), lo.1.min(q.1));
            hi = (hi.0.max(q.0), hi.1.max(q.1));
        }
        !self.hides(Rect::new(lo.0, lo.1, hi.0 - lo.0, hi.1 - lo.1))
    }

    pub fn fill(&mut self, path: &Path, p: Place, color: Color) {
        let last = path.ends.last().copied().unwrap_or(0);
        if path.pts.is_empty() {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (x, y) in &path.pts {
            let (x, y) = p.map(*x, *y);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        let c = self.clip;
        let (l, t) = ((x0.floor() as i32).max(c[0]), (y0.floor() as i32).max(c[1]));
        let (r, b) = ((x1.ceil() as i32).min(c[2]), (y1.ceil() as i32).min(c[3]));
        if l >= r || t >= b {
            return;
        }
        let (w, h) = ((r - l) as usize, (b - t) as usize);
        let stride = w + 2;
        let mut acc = std::mem::take(&mut self.acc);
        acc.clear();
        acc.resize(stride * h, 0.0);
        let mut from = 0;
        let open = if last < path.pts.len() { Some(path.pts.len()) } else { None };
        for end in path.ends.iter().copied().chain(open) {
            let shape = &path.pts[from..end];
            for i in 0..shape.len() {
                let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
                let (a, b) = (p.map(a.0, a.1), p.map(b.0, b.1));
                edge(
                    &mut acc,
                    stride,
                    h,
                    (a.0 - l as f32, a.1 - t as f32),
                    (b.0 - l as f32, b.1 - t as f32),
                );
            }
            from = end;
        }
        let a = (color >> 24) + (color >> 31);
        for y in 0..h {
            let mut sum = 0.0;
            let row = &acc[y * stride..y * stride + w];
            let at = self.at(l, t + y as i32);
            for (cover, dst) in row.iter().zip(&mut self.px[at..at + w]) {
                sum += cover;
                let k = (sum.abs().min(1.0) * a as f32 + 0.5) as u32;
                if k > 0 {
                    blend(dst, color, k);
                }
            }
        }
        // Scratch memory for a shape as large as the window isn't kept.
        self.acc = if acc.capacity() > BLOCK * 2 { Vec::new() } else { acc };
    }

    /// A rectangle with round corners, the shape drawn most.
    pub fn round(&mut self, r: Rect, rad: f32, color: Color) {
        if !self.hides(r) {
            // The middle is a plain block; only the ends need smooth edges.
            self.fill(&Path::new().round(r, rad), Place::at(0.0, 0.0, 1.0), color);
        }
    }

    /// An outline of even width just inside `r`.
    pub fn frame(&mut self, r: Rect, rad: f32, width: f32, color: Color) {
        if !self.hides(r) {
            let p = Path::new()
                .round(r, rad)
                .hole(Path::new().round(r.grow(-width), (rad - width).max(0.0)));
            self.fill(&p, Place::at(0.0, 0.0, 1.0), color);
        }
    }

    /// A soft shadow around `r`, not under it.
    pub fn shadow(&mut self, r: Rect, rad: f32, blur: f32, drop: f32, strength: f32) {
        let s = Rect::new(r.x, r.y + drop, r.w, r.h);
        let all = s.grow(blur);
        if self.hides(all) {
            return;
        }
        let c = self.clip;
        let (x0, x1) = ((all.x as i32).max(c[0]), ((all.x + all.w).ceil() as i32).min(c[2]));
        let (y0, y1) = ((all.y as i32).max(c[1]), ((all.y + all.h).ceil() as i32).min(c[3]));
        let (cx, cy) = s.mid();
        let (hw, hh) = (s.w / 2.0 - rad, s.h / 2.0 - rad);
        let inside = r.grow(-rad.max(1.0));
        for y in y0..y1 {
            let dy = ((y as f32 + 0.5 - cy).abs() - hh).max(0.0);
            let under = y as f32 >= inside.y && (y as f32) < inside.y + inside.h;
            let mut x = x0;
            while x < x1 {
                // What the card covers anyway is skipped.
                if under && x as f32 >= inside.x && (x as f32) < inside.x + inside.w {
                    x = (inside.x + inside.w) as i32 + 1;
                    continue;
                }
                let dx = ((x as f32 + 0.5 - cx).abs() - hw).max(0.0);
                let d = (dx * dx + dy * dy).sqrt() - rad;
                let t = 1.0 - ((d + blur * 0.35) / (blur * 1.35)).clamp(0.0, 1.0);
                let a = (t * t * strength * 256.0) as u32;
                if a > 0 {
                    let at = self.at(x, y);
                    blend(&mut self.px[at], 0, a.min(255));
                }
                x += 1;
            }
        }
    }

    /// Cloth: one colour, woven. Every thread is a little lighter or darker
    /// than the next, and always the same one is.
    pub fn cloth(&mut self, color: Color) {
        const N: usize = 256;
        if self.weave.0 != color || self.weave.1.is_empty() {
            let threads: [u32; 16] = std::array::from_fn(|i| {
                let by = i as i32 / 2 - 4;
                let ch = |s: u32| ((((color >> s) & 255) as i32 + by).clamp(0, 255) as u32) << s;
                ch(16) | ch(8) | ch(0)
            });
            let one = |i: usize| {
                let (x, y) = (i % N, i / N);
                let h = ((x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0x9E37_79B1)).wrapping_mul(0xC2B2_AE35);
                // Over and under, like a real weave.
                threads[(h >> 29) as usize + ((x ^ y) & 1) * 4]
            };
            self.weave = (color, (0..N * N).map(one).collect());
        }
        let c = self.clip;
        for y in c[1]..c[3] {
            let row = &self.weave.1[(y as usize % N) * N..][..N];
            let mut x = c[0];
            while x < c[2] {
                let from = x as usize % N;
                let n = (N - from).min((c[2] - x) as usize);
                let at = ((y - self.part[1]) * (self.part[2] - self.part[0]) + x - self.part[0]) as usize;
                self.px[at..at + n].copy_from_slice(&row[from..from + n]);
                x += n as i32;
            }
        }
    }

    /// Finds or draws a stamp: a small picture with see-through parts, kept
    /// so that a card in motion is copied and not drawn anew each time.
    /// `draw` gets a canvas of `w` by `h`.
    pub fn stamp(&mut self, key: u32, w: i32, h: i32, draw: impl Fn(&mut Canvas)) -> usize {
        self.keep(key, w, h, false, draw)
    }

    /// A stamp without see-through parts, in half the time.
    pub fn scene(&mut self, key: u32, w: i32, h: i32, draw: impl Fn(&mut Canvas)) -> usize {
        self.keep(key, w, h, true, draw)
    }

    fn keep(&mut self, key: u32, w: i32, h: i32, solid: bool, draw: impl Fn(&mut Canvas)) -> usize {
        self.turn += 1;
        if let Some(i) = self.stamps.iter().position(|s| (s.key, s.w, s.h) == (key, w, h)) {
            self.stamps[i].used = self.turn;
            return i;
        }
        let size = (w * h) as usize;
        while self.stamps.iter().map(|s| s.px.len()).sum::<usize>() + size > STAMPS && !self.stamps.is_empty() {
            let old = (0..self.stamps.len()).min_by_key(|i| self.stamps[*i].used).unwrap_or(0);
            self.stamps.swap_remove(old);
        }
        // Drawn on black and on white: the difference is what shows through.
        let mut dark = Canvas::new(w, h);
        draw(&mut dark);
        if solid {
            dark.px.iter_mut().for_each(|p| *p |= 0xFF00_0000);
        } else {
            let mut light = Canvas::new(w, h);
            light.px.fill(0xFF_FFFF);
            draw(&mut light);
            for (d, l) in dark.px.iter_mut().zip(&light.px) {
                let through = [0, 8, 16].map(|s| ((l >> s) & 255).saturating_sub((*d >> s) & 255));
                let through = through[0].max(through[1]).max(through[2]);
                *d = (*d & 0xFF_FFFF) | ((255 - through) << 24);
            }
        }
        self.stamps.push(Stamp {
            key,
            w,
            h,
            runs: dark.px.chunks_exact(w as usize).map(longest).collect(),
            px: dark.px,
            used: self.turn,
        });
        self.stamps.len() - 1
    }

    /// Copies a stamp with its corner at (x, y). `fade` 1 is solid, 0 gone.
    pub fn put(&mut self, stamp: usize, x: i32, y: i32, fade: f32) {
        let s = &self.stamps[stamp];
        let c = self.clip;
        let (l, r) = (x.max(c[0]), (x + s.w).min(c[2]));
        let (t, b) = (y.max(c[1]), (y + s.h).min(c[3]));
        if l >= r || t >= b {
            return;
        }
        let k = (fade.clamp(0.0, 1.0) * 256.0) as u32;
        let wide = self.part[2] - self.part[0];
        for row in t..b {
            let line = &s.px[((row - y) * s.w) as usize..][..s.w as usize];
            let to = ((row - self.part[1]) * wide + l - self.part[0]) as usize;
            let line = &line[(l - x) as usize..(r - x) as usize];
            let out = &mut self.px[to..to + line.len()];
            if k < 256 {
                for (d, p) in out.iter_mut().zip(line) {
                    lay(d, dim(*p, k));
                }
                continue;
            }
            // The run in the middle is copied or skipped as a whole.
            let run = s.runs[(row - y) as usize];
            let inside = |v: u16| ((v as i32).clamp(l - x, r - x) - (l - x)) as usize;
            let (a, b) = (inside(run.0), inside(run.1));
            for (d, p) in out[..a].iter_mut().zip(&line[..a]) {
                lay(d, *p);
            }
            if b > a && line[a] != 0 {
                out[a..b].copy_from_slice(&line[a..b]);
                // The top byte is not part of the picture's colour, and
                // Windows ignores it.
            }
            for (d, p) in out[b..].iter_mut().zip(&line[b..]) {
                lay(d, *p);
            }
        }
    }

    /// Copies a stamp into `r`, stretched or squeezed.
    pub fn put_in(&mut self, stamp: usize, r: Rect, fade: f32) {
        let s = &self.stamps[stamp];
        let c = self.clip;
        let (l, rr) = ((r.x.floor() as i32).max(c[0]), ((r.x + r.w).ceil() as i32).min(c[2]));
        let (t, b) = ((r.y.floor() as i32).max(c[1]), ((r.y + r.h).ceil() as i32).min(c[3]));
        if l >= rr || t >= b || r.w < 1.0 || r.h < 1.0 {
            return;
        }
        let k = (fade.clamp(0.0, 1.0) * 256.0) as u32;
        let (sx, sy) = (s.w as f32 / r.w, s.h as f32 / r.h);
        let wide = self.part[2] - self.part[0];
        if r.h as i32 == s.h && r.y.fract() == 0.0 {
            // Only narrower, as a card that turns: one row at a time, with
            // the empty middle of a shadow left out. 16.16 fixed point.
            let step = (sx * 65536.0) as i32;
            let first = (((l as f32 + 0.5 - r.x) * sx - 0.5) * 65536.0) as i32;
            for y in t..b {
                let row = y - r.y as i32;
                let line = &s.px[(row * s.w) as usize..][..s.w as usize];
                let run = s.runs[row as usize];
                let hollow = run.1 > run.0 && line[run.0 as usize] == 0;
                let (from, to) = if hollow { (run.0 as i32 + 1, run.1 as i32 - 1) } else { (0, 0) };
                let at = ((y - self.part[1]) * wide + l - self.part[0]) as usize;
                let out = &mut self.px[at..at + (rr - l) as usize];
                let mut u = first;
                let mut i = 0;
                while i < out.len() {
                    let x = u >> 16;
                    if x >= from && x < to {
                        let skip = (((to << 16) - u) / step + 1) as usize;
                        i += skip;
                        u += step * skip as i32;
                        continue;
                    }
                    let get = |x: i32| line.get(x as usize).copied().unwrap_or(0);
                    let p = blur(get(x), get(x + 1), ((u & 0xFFFF) >> 8) as u32);
                    lay(&mut out[i], if k == 256 { p } else { dim(p, k) });
                    i += 1;
                    u += step;
                }
            }
            return;
        }
        let get = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= s.w || y >= s.h {
                0
            } else {
                s.px[(y * s.w + x) as usize]
            }
        };
        for y in t..b {
            let v = (y as f32 + 0.5 - r.y) * sy - 0.5;
            let (y0, fy) = (v.floor() as i32, ((v - v.floor()) * 256.0) as u32);
            for x in l..rr {
                let u = (x as f32 + 0.5 - r.x) * sx - 0.5;
                let (x0, fx) = (u.floor() as i32, ((u - u.floor()) * 256.0) as u32);
                let top = blur(get(x0, y0), get(x0 + 1, y0), fx);
                let low = blur(get(x0, y0 + 1), get(x0 + 1, y0 + 1), fx);
                let at = ((y - self.part[1]) * wide + x - self.part[0]) as usize;
                lay(&mut self.px[at], dim(blur(top, low, fy), k));
            }
        }
    }

    /// Draws `text` with its baseline at `y`; returns where it ends.
    pub fn text(&mut self, face: Face, size: f32, x: f32, y: f32, text: &str, color: Color) -> f32 {
        let mut x = x;
        for ch in text.chars() {
            if let Some(g) = glyph(face, ch) {
                if !self.hides(Rect::new(x - size * 0.2, y - size * 1.1, size * 1.5, size * 1.5)) {
                    self.fill(&g.path(), Place::at(x, y, size / 1000.0).scale(1.0, -1.0), color);
                }
                x += g.advance as f32 * size / 1000.0;
            }
        }
        x
    }

    /// One letter in the middle of `(x, y)`, sized and turned by `p`.
    #[allow(clippy::too_many_arguments)]
    pub fn letter(&mut self, face: Face, ch: char, size: f32, x: f32, y: f32, p: Place, color: Color) {
        if let Some(g) = glyph(face, ch) {
            let path = g.path();
            let k = size / 1000.0;
            let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for q in &path.pts {
                lo = (lo.0.min(q.0), lo.1.min(q.1));
                hi = (hi.0.max(q.0), hi.1.max(q.1));
            }
            let (mx, my) = ((lo.0 + hi.0) / 2.0 * k, (lo.1 + hi.1) / 2.0 * k);
            self.fill(&path, p.shift(x - mx, y + my).scale(k, -k), color);
        }
    }
}

/// One edge of a shape, as the share of each pixel it covers and what lies
/// to its right.
fn edge(acc: &mut [f32], stride: usize, h: usize, a: (f32, f32), b: (f32, f32)) {
    if a.1 == b.1 {
        return;
    }
    // Cut where it leaves the picture sideways; each piece is then wholly
    // inside or wholly out, and a clip changes nothing within it.
    for x in [0.0, (stride - 2) as f32] {
        if (a.0 < x - 1e-3 && b.0 > x + 1e-3) || (a.0 > x + 1e-3 && b.0 < x - 1e-3) {
            let cut = (x, a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0));
            edge(acc, stride, h, a, cut);
            return edge(acc, stride, h, cut, b);
        }
    }
    let (dir, a, b) = if a.1 < b.1 { (1.0, a, b) } else { (-1.0, b, a) };
    let slope = (b.0 - a.0) / (b.1 - a.1);
    let max = (stride - 2) as f32;
    let y0 = a.1.max(0.0);
    let y1 = b.1.min(h as f32);
    let mut y = y0;
    while y < y1 {
        let row = y as usize;
        let next = ((row + 1) as f32).min(y1);
        let dy = next - y;
        let xa = (a.0 + (y - a.1) * slope).clamp(0.0, max);
        let xb = (a.0 + (next - a.1) * slope).clamp(0.0, max);
        let (xl, xr) = if xa < xb { (xa, xb) } else { (xb, xa) };
        let line = &mut acc[row * stride..(row + 1) * stride];
        let d = dy * dir;
        let i = xl as usize;
        if xr <= (i + 1) as f32 {
            let mid = (xl + xr) / 2.0 - i as f32;
            line[i] += d * (1.0 - mid);
            line[i + 1] += d * mid;
        } else {
            let per = d / (xr - xl);
            let mut x = xl;
            let mut covered = 0.0;
            let mut j = i;
            while x < xr {
                let to = ((j + 1) as f32).min(xr);
                let part = (to - x) * per;
                let mid = (x + to) / 2.0 - j as f32;
                line[j] += part * (1.0 - mid);
                line[j + 1] += part * mid;
                covered += part;
                x = to;
                j += 1;
            }
            debug_assert!((covered - d).abs() < 1e-2);
        }
        y = next;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    /// Besley, a Clarendon: names, and the numbers on the cards.
    Serif,
    /// Archivo: buttons and sentences.
    Sans,
    /// The characters on the Mahjong tiles.
    Tile,
}

struct Glyph {
    advance: u16,
    data: &'static [u8],
    contours: u8,
}

static TYPE: &[u8] = include_bytes!("../assets/type.bin");

fn le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn glyph(face: Face, ch: char) -> Option<Glyph> {
    let mut at = 2;
    for _ in 0..le(TYPE) {
        let (f, code, advance, contours) = (TYPE[at], le(&TYPE[at + 1..]), le(&TYPE[at + 3..]), TYPE[at + 5]);
        let start = at + 6;
        at = start;
        for _ in 0..contours {
            at += 1 + TYPE[at] as usize * 4;
        }
        if f == face as u8 && code as u32 == ch as u32 {
            return Some(Glyph {
                advance,
                data: &TYPE[start..at],
                contours,
            });
        }
    }
    None
}

impl Glyph {
    fn path(&self) -> Path {
        let mut p = Path::new();
        let mut at = 0;
        for _ in 0..self.contours {
            let n = self.data[at] as usize;
            at += 1;
            let pt = |i: usize| {
                let b = &self.data[at + (i % n) * 4..];
                let (x, y) = (le(b) as i16, le(&b[2..]) as i16);
                ((x >> 1) as f32, y as f32, x & 1 == 1)
            };
            let first = (0..n).find(|i| pt(*i).2);
            // A shape with no corner starts half way between two of its curves.
            let (s, base) = match first {
                Some(i) => ((pt(i).0, pt(i).1), i + 1),
                None => (((pt(0).0 + pt(n - 1).0) / 2.0, (pt(0).1 + pt(n - 1).1) / 2.0), 0),
            };
            p = p.go(s.0, s.1);
            let mut ctl: Option<(f32, f32)> = None;
            for i in base..base + n {
                let (x, y, on) = pt(i);
                p = match (ctl.take(), on) {
                    (None, true) => p.line(x, y),
                    (Some(c), true) => p.quad(c.0, c.1, x, y),
                    (None, false) => {
                        ctl = Some((x, y));
                        p
                    }
                    (Some(c), false) => {
                        ctl = Some((x, y));
                        p.quad(c.0, c.1, (c.0 + x) / 2.0, (c.1 + y) / 2.0)
                    }
                };
            }
            if let Some(c) = ctl {
                p = p.quad(c.0, c.1, s.0, s.1);
            }
            at += n * 4;
        }
        p.close();
        p
    }
}

pub fn width(face: Face, size: f32, text: &str) -> f32 {
    text.chars()
        .filter_map(|c| glyph(face, c))
        .map(|g| g.advance as f32 * size / 1000.0)
        .sum()
}

#[cfg(test)]
impl Canvas {
    /// Draws only `r` next, as the window does, and keeps the rest.
    pub fn turn(&mut self, r: Rect) {
        self.clip = self.part;
        self.clip(r);
    }
    pub fn whole(&mut self) {
        self.clip = self.part;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(c: &Canvas) -> f32 {
        c.px.iter().map(|p| (p & 255) as f32 / 255.0).sum()
    }

    #[test]
    fn a_shape_covers_its_area() {
        let mut c = Canvas::new(60, 60);
        c.fill(
            &Path::new().go(10.25, 10.5).line(40.75, 10.5).line(40.75, 30.0).line(10.25, 30.0),
            Place::at(0.0, 0.0, 1.0),
            !0,
        );
        assert!((covered(&c) - 30.5 * 19.5).abs() < 2.0, "{}", covered(&c));
        let mut c = Canvas::new(60, 60);
        c.fill(&Path::new().oval(30.0, 30.0, 20.0, 20.0), Place::at(0.0, 0.0, 1.0), !0);
        assert!((covered(&c) - 1256.6).abs() < 8.0, "{}", covered(&c));
    }

    #[test]
    fn a_clip_cuts_without_changing_the_rest() {
        let shape = Path::new().oval(30.0, 30.0, 40.0, 25.0);
        let mut whole = Canvas::new(60, 60);
        whole.fill(&shape, Place::at(0.0, 0.0, 1.0), !0);
        let mut part = Canvas::new(60, 60);
        part.clip(Rect::new(20.0, 15.0, 20.0, 20.0));
        part.fill(&shape, Place::at(0.0, 0.0, 1.0), !0);
        for y in 0..60 {
            for x in 0..60 {
                let i = y * 60 + x;
                if (20..40).contains(&x) && (15..35).contains(&y) {
                    let d = (part.px[i] & 255).abs_diff(whole.px[i] & 255);
                    assert!(d <= 2, "{x},{y}: {d}");
                } else {
                    assert_eq!(part.px[i], 0);
                }
            }
        }
    }

    #[test]
    fn a_hole_is_empty() {
        let mut c = Canvas::new(60, 60);
        c.frame(Rect::new(5.0, 5.0, 50.0, 50.0), 4.0, 3.0, !0);
        assert_eq!(c.px[30 * 60 + 30], 0);
        assert_eq!(c.px[30 * 60 + 6] & 255, 255);
    }

    #[test]
    fn every_letter_the_games_use_is_there() {
        for ch in ('!'..='~').chain([' ', '·', '×', '’', '…', '–']) {
            assert!(glyph(Face::Serif, ch).is_some() && glyph(Face::Sans, ch).is_some(), "{ch:?}");
        }
        for ch in "一二三四五六七八九萬東南西北中發春夏秋冬梅蘭竹菊".chars() {
            assert!(glyph(Face::Tile, ch).is_some(), "{ch}");
        }
    }

    #[test]
    fn nothing_is_drawn_outside() {
        let mut c = Canvas::new(20, 20);
        c.shadow(Rect::new(-30.0, -30.0, 100.0, 100.0), 5.0, 9.0, 3.0, 0.5);
        c.text(Face::Serif, 90.0, -40.0, 10.0, "Wide", !0);
        c.fill(&Path::new().oval(0.0, 0.0, 500.0, 500.0), Place::at(-5.0, 30.0, 1.0), !0);
    }
}
