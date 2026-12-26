//! The screens and what a click, a drag or a key does. Knows nothing about
//! Windows: it is told the time and the mouse, and says what to draw again.

use crate::art::{self, Square, TABLES, TALL};
use crate::cards::{Card, Hint, Kind, Move, Role, Table, UP};
use crate::gfx::*;
use crate::mines::Field;
use crate::theme::*;
use crate::tiles::Wall;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Home,
    Open(usize),
    Mode(usize),
    Undo,
    Hint,
    Shuffle,
    New,
    Color(usize),
    /// A pile as a whole: the stock, or a place to put cards.
    Pile(usize),
    Card(usize, usize),
    Cell(usize),
    Tile(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Enter,
    Space,
    Esc,
    Tab,
    Undo,
    Char(char),
}

enum Game {
    None,
    Cards(Table),
    Mines(Field),
    Tiles(Wall),
}

/// What [`App::wait`] answers while something moves: draw every frame.
pub const FRAME: u32 = 0;

/// Name, first mode and the names of its modes.
pub const GAMES: [(&str, usize, &[&str]); 5] = [
    ("Solitaire", 0, &["Draw one", "Draw three"]),
    ("Spider", 2, &["One suit", "Two suits", "Four suits"]),
    ("FreeCell", 5, &[""]),
    ("Mines", 6, &["Small", "Medium", "Large"]),
    ("Mahjong", 9, &["Moon", "Two hills"]),
];
const MODES: usize = 11;

/// The smallest window the layout is made for, at 100 % scaling.
pub const MIN: (i32, i32) = (820, 560);

fn game_of(mode: usize) -> usize {
    (0..5).rev().find(|g| GAMES[*g].1 <= mode).unwrap_or(0)
}

fn kind_of(mode: usize) -> Option<Kind> {
    Some(match mode {
        0 => Kind::Klondike(1),
        1 => Kind::Klondike(3),
        2 => Kind::Spider(1),
        3 => Kind::Spider(2),
        4 => Kind::Spider(4),
        5 => Kind::FreeCell,
        _ => return None,
    })
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Stat {
    played: u32,
    won: u32,
    streak: u32,
    /// Seconds of the fastest win; 0 before the first.
    best: u32,
}

#[derive(Clone, Copy)]
struct Slot {
    pile: usize,
    at: usize,
    card: Card,
    rect: Rect,
}

struct Flight {
    pile: usize,
    at: usize,
    card: Card,
    from: Rect,
    to: Rect,
    start: u64,
    time: u32,
    drawn: Option<Rect>,
    /// How far off the table it starts: a card let go comes down.
    lift: f32,
    /// What it showed before, when it turns over on the way.
    was: Option<Card>,
}

/// A square of Mines that changes: what it showed, and when it starts.
struct Turning {
    cell: usize,
    was: Square,
    start: u64,
}

/// A matched tile on its way to the other one.
struct Leaving {
    tile: u8,
    from: Rect,
    to: (f32, f32),
    start: u64,
}

struct Drag {
    pile: usize,
    at: usize,
    from: (f32, f32),
    to: (f32, f32),
    moved: bool,
    start: u64,
}

struct Button {
    rect: Rect,
    label: &'static str,
    act: Act,
    look: Look,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Quiet,
    Chosen,
    Strong,
    Off,
}

/// What lies under the mouse, for Windows: it moves, sizes and closes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Min,
    Max,
    Close,
    /// Empty bar: the window is held here.
    Grip,
    Inside,
}

pub struct App {
    pub w: f32,
    pub h: f32,
    s: f32,
    now: u64,
    /// The moment the picture shows; only [`App::tick`] moves it on.
    shown: u64,
    /// Windows is set to show no animations.
    pub calm: bool,
    home: bool,
    mode: usize,
    last: [usize; 5],
    color: usize,
    game: Game,
    done: bool,
    stats: [Stat; MODES],
    saves: [Option<Vec<u8>>; MODES],
    /// The game that "New game" put aside, with the numbers from before.
    dropped: Option<(Vec<u8>, Stat)>,
    active: u32,
    played: bool,
    seen: u64,
    seed: u32,
    flights: Vec<Flight>,
    drag: Option<Drag>,
    /// The card just let go.
    held: Option<Card>,
    picked: Option<(usize, usize)>,
    chosen: Option<usize>,
    hint: Vec<Rect>,
    hint_end: u64,
    toast: Option<(&'static str, u64)>,
    toast_at: u64,
    hover: Option<Act>,
    pressed: Option<Act>,
    focus: Option<Act>,
    party: Option<u64>,
    turning: Vec<Turning>,
    leaving: Vec<Leaving>,
    /// Since when a tile is chosen, the wall is laid, the start menu shows
    /// this picture (and before it which one), the mouse is on a button.
    chosen_at: u64,
    laid_at: Option<u64>,
    front_at: Option<(u64, usize)>,
    hover_at: u64,
    damage: Vec<Rect>,
    /// The game whose picture the start menu shows.
    front: usize,
    pub maximised: bool,
    part: Option<Part>,
    /// Where the focus ring was drawn last.
    ring: Option<Rect>,
}

struct Geo {
    cw: f32,
    ch: f32,
    x: f32,
    step: f32,
    top: f32,
    row: f32,
}

impl App {
    pub fn new(seed: u32) -> Self {
        Self {
            w: 1.0,
            h: 1.0,
            s: 1.0,
            now: 0,
            shown: 0,
            calm: false,
            home: true,
            mode: 0,
            last: [0, 2, 5, 6, 9],
            color: 0,
            game: Game::None,
            done: false,
            stats: [Stat::default(); MODES],
            saves: Default::default(),
            dropped: None,
            active: 0,
            played: false,
            seen: 0,
            seed,
            flights: Vec::new(),
            drag: None,
            held: None,
            picked: None,
            chosen: None,
            hint: Vec::new(),
            hint_end: 0,
            toast: None,
            toast_at: 0,
            hover: None,
            pressed: None,
            focus: None,
            party: None,
            turning: Vec::new(),
            leaving: Vec::new(),
            chosen_at: 0,
            laid_at: None,
            front_at: None,
            hover_at: 0,
            damage: Vec::new(),
            front: 0,
            maximised: false,
            part: None,
            ring: None,
        }
    }

    pub fn resize(&mut self, w: i32, h: i32, scale: f32) {
        (self.w, self.h, self.s) = (w.max(1) as f32, h.max(1) as f32, scale);
        self.flights.clear();
        self.turning.clear();
        self.leaving.clear();
        self.laid_at = None;
        self.front_at = None;
        self.drag = None;
        self.clear_hint();
        self.all();
    }

    /// What must be drawn again, in as few pieces as sensible.
    pub fn take_damage(&mut self) -> Vec<Rect> {
        let ring = self.focus.and_then(|a| self.act_rect(a));
        if ring != self.ring {
            for r in [self.ring, ring].into_iter().flatten() {
                self.touch(r.grow(8.0 * self.s));
            }
            self.ring = ring;
        }
        let mut out: Vec<Rect> = Vec::new();
        let window = Rect::new(0.0, 0.0, self.w, self.h);
        for r in std::mem::take(&mut self.damage) {
            if r.overlap(&window) == 0.0 {
                continue;
            }
            let mut r = r;
            while let Some(i) = out.iter().position(|o| o.overlap(&r) > 0.0) {
                r = r.union(&out.swap_remove(i));
            }
            out.push(r);
        }
        out
    }
    /// Whether anything waits to be drawn.
    pub fn dirty(&self) -> bool {
        !self.damage.is_empty()
    }
    /// Whether anything was played since the last call.
    pub fn changed(&mut self) -> bool {
        std::mem::take(&mut self.played)
    }
    fn all(&mut self) {
        self.damage.clear();
        self.touch(Rect::new(0.0, 0.0, self.w, self.h));
    }
    fn touch(&mut self, r: Rect) {
        self.damage.push(r);
    }
    /// A card's place with the shadow it can throw.
    fn touch_card(&mut self, r: Rect) {
        self.touch(r.grow(r.w * 0.26));
    }

    pub fn title(&self) -> &'static str {
        if self.home { "Plumedeck" } else { GAMES[game_of(self.mode)].0 }
    }

    // ------------------------------------------------------------- Saving

    fn game_bytes(&self) -> Option<Vec<u8>> {
        let b = match &self.game {
            _ if self.done => return None,
            Game::None => return None,
            Game::Cards(t) => t.save(),
            Game::Mines(f) => f.save(),
            Game::Tiles(w) => w.save(),
        };
        let mut out = self.active.to_le_bytes().to_vec();
        out.extend(b);
        Some(out)
    }

    fn read_game(&mut self, mode: usize, b: &[u8]) -> bool {
        let Some((time, b)) = b.split_first_chunk::<4>() else {
            return false;
        };
        let game = match kind_of(mode) {
            Some(k) => Table::load(k, b).map(Game::Cards),
            None if mode < 9 => Field::load(mode - 6, b).map(Game::Mines),
            None => Wall::load(mode - 9, b).map(Game::Tiles),
        };
        let Some(game) = game else { return false };
        self.game = game;
        self.active = u32::from_le_bytes(*time);
        true
    }

    pub fn save(&mut self) -> Vec<u8> {
        self.store();
        let mut out = b"PLUME1".to_vec();
        out.push(self.color as u8);
        out.extend(self.last.map(|m| m as u8));
        out.push(if self.home { 255 } else { self.mode as u8 });
        for s in &self.stats {
            for n in [s.played, s.won, s.streak, s.best] {
                out.extend(n.to_le_bytes());
            }
        }
        for s in &self.saves {
            let b = s.as_deref().unwrap_or(&[]);
            out.extend((b.len() as u16).to_le_bytes());
            out.extend(b);
        }
        out
    }

    /// Reads what [`App::save`] wrote. Anything odd is left at its default.
    pub fn load(&mut self, b: &[u8]) -> Option<()> {
        let b = b.strip_prefix(b"PLUME1")?;
        let (head, b) = b.split_at_checked(7)?;
        self.color = (head[0] as usize).min(TABLES.len() - 1);
        for g in 0..5 {
            let m = head[1 + g] as usize;
            if m < MODES && game_of(m) == g {
                self.last[g] = m;
            }
        }
        let (nums, mut b) = b.split_at_checked(MODES * 16)?;
        for (s, n) in self.stats.iter_mut().zip(nums.chunks_exact(16)) {
            let at = |i: usize| u32::from_le_bytes([n[i], n[i + 1], n[i + 2], n[i + 3]]);
            *s = Stat {
                played: at(0),
                won: at(4),
                streak: at(8),
                best: at(12),
            };
        }
        for s in &mut self.saves {
            let (n, rest) = b.split_first_chunk::<2>()?;
            let (one, rest) = rest.split_at_checked(u16::from_le_bytes(*n) as usize)?;
            *s = (!one.is_empty()).then(|| one.to_vec());
            b = rest;
        }
        if (head[6] as usize) < MODES {
            self.enter(head[6] as usize);
        }
        Some(())
    }

    /// Keeps the running game for later.
    fn store(&mut self) {
        if !matches!(self.game, Game::None) {
            self.saves[self.mode] = self.game_bytes();
        }
    }

    // -------------------------------------------------------- Going around

    fn enter(&mut self, mode: usize) {
        self.store();
        self.reset();
        self.home = false;
        self.mode = mode;
        self.last[game_of(mode)] = mode;
        self.dropped = None;
        match self.saves[mode].take() {
            Some(b) if self.read_game(mode, &b) => {}
            _ => self.fresh(),
        }
        self.all();
    }

    fn go_home(&mut self) {
        self.store();
        self.reset();
        self.game = Game::None;
        self.home = true;
        self.front = game_of(self.mode);
        self.dropped = None;
        self.all();
    }

    fn reset(&mut self) {
        self.flights.clear();
        self.drag = None;
        self.picked = None;
        self.chosen = None;
        self.clear_hint();
        self.toast = None;
        self.hover = None;
        self.party = None;
        self.turning.clear();
        self.leaving.clear();
        self.laid_at = None;
        self.front_at = None;
        self.done = false;
    }

    /// A new game of the current mode.
    fn fresh(&mut self) {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // The high bits of such a number are the good ones.
        let seed = self.seed >> 8;
        self.active = 0;
        self.done = false;
        self.game = match kind_of(self.mode) {
            Some(k) => Game::Cards(Table::deal(k, seed)),
            None if self.mode < 9 => Game::Mines(Field::new(self.mode - 6, seed)),
            None => Game::Tiles(Wall::new(self.mode - 9, seed)),
        };
        if let Game::Cards(t) = &self.game {
            // Dealt out one after another from the stock, or from below.
            let slots = self.slots();
            let deck = match t.kind {
                Kind::FreeCell => Rect::new(self.w / 2.0, self.h, slots[0].rect.w, slots[0].rect.h),
                _ => slots[0].rect,
            };
            let mut order: Vec<Slot> = slots.into_iter().filter(|s| t.role(s.pile) == Role::Column).collect();
            order.sort_by_key(|s| s.at);
            let now = self.now;
            if !self.calm {
                let gap = if order.len() > 40 { 12 } else { 22 };
                let turns = !matches!(t.kind, Kind::FreeCell);
                self.flights = order
                    .iter()
                    .enumerate()
                    .map(|(i, s)| Flight {
                        pile: s.pile,
                        at: s.at,
                        card: s.card,
                        from: deck,
                        to: s.rect,
                        start: now + i as u64 * gap,
                        time: DEAL,
                        drawn: None,
                        lift: 0.0,
                        // The last card of a column turns up as it lands.
                        was: (turns && s.card & UP != 0).then_some(s.card & !UP),
                    })
                    .collect();
            }
        } else if matches!(self.game, Game::Tiles(_)) && !self.calm {
            self.laid_at = Some(self.now);
        }
    }

    fn started(&self) -> bool {
        match &self.game {
            Game::None => false,
            Game::Cards(t) => t.moves > 0,
            Game::Mines(f) => f.started(),
            Game::Tiles(w) => w.moves > 0,
        }
    }

    fn new_game(&mut self) {
        self.dropped = None;
        let mut aside = None;
        if self.started() && !self.done {
            aside = self.game_bytes().map(|b| (b, self.stats[self.mode]));
            self.stats[self.mode].played += 1;
            self.stats[self.mode].streak = 0;
        }
        self.reset();
        self.fresh();
        self.all();
        if aside.is_some() && !matches!(self.game, Game::Mines(_)) {
            self.dropped = aside;
            self.say("New game. Undo brings the last one back.");
        }
    }

    fn undo(&mut self) {
        if self.done {
            return;
        }
        let before = self.slots();
        let ok = match &mut self.game {
            Game::Cards(t) => t.undo(),
            Game::Tiles(w) => w.undo(),
            _ => return,
        };
        if self.chosen.take().is_some() | self.picked.take().is_some() || matches!(self.game, Game::Tiles(_)) {
            self.all();
        }
        self.clear_hint();
        if ok {
            self.fly(before, 0);
        } else if let Some((b, stat)) = self.dropped.take() {
            self.reset();
            self.read_game(self.mode, &b);
            self.stats[self.mode] = stat;
            self.all();
        }
        self.bar_changed();
    }

    fn can_undo(&self) -> bool {
        !self.done
            && match &self.game {
                Game::Cards(t) => t.can_undo() || self.dropped.is_some(),
                Game::Tiles(w) => w.can_undo() || self.dropped.is_some(),
                _ => false,
            }
    }

    fn show_hint(&mut self) {
        self.clear_hint();
        let mut rects = Vec::new();
        let text = match &self.game {
            Game::Cards(t) if !self.done => match t.hint() {
                Hint::Move(m) => {
                    let slots = self.slots();
                    let run = slots.iter().filter(|s| s.pile == m.from && s.at >= m.at).map(|s| s.rect);
                    rects.extend(run.reduce(|a, b| a.union(&b)));
                    rects.push(self.end_of(m.to));
                    None
                }
                Hint::Deal => {
                    rects.push(self.end_of(0));
                    None
                }
                Hint::Nothing => Some("No moves left. Undo a few, or start a new game."),
            },
            Game::Tiles(w) if !self.done => match w.hint() {
                Some((a, b)) => {
                    rects.extend([self.tile_rect(a), self.tile_rect(b)]);
                    None
                }
                None => Some("No free pairs left. Shuffle, or undo a few."),
            },
            _ => return,
        };
        if let Some(t) = text {
            self.say(t);
        }
        for r in &rects {
            self.touch(r.grow(12.0 * self.s));
        }
        self.hint = rects;
        self.hint_end = self.now + HINT_TIME as u64;
    }

    fn clear_hint(&mut self) {
        for r in std::mem::take(&mut self.hint) {
            self.touch(r.grow(12.0 * self.s));
        }
    }

    fn say(&mut self, text: &'static str) {
        self.touch(self.toast_rect());
        self.toast = Some((text, self.now + TOAST_TIME as u64));
        self.toast_at = self.now;
    }
    fn toast_rect(&self) -> Rect {
        let h = (CONTROL + S6 * 2.0) * self.s;
        Rect::new(0.0, self.h - h, self.w, h)
    }

    /// After anything that can end a game.
    fn check(&mut self) {
        self.bar_changed();
        let (won, lost) = match &self.game {
            Game::Cards(t) => (t.won(), false),
            Game::Mines(f) => (f.won(), f.hit.is_some()),
            Game::Tiles(w) => (w.won(), false),
            Game::None => return,
        };
        if self.done || !(won || lost) {
            return;
        }
        self.done = true;
        self.dropped = None;
        let secs = (self.active / 1000).max(1);
        let s = &mut self.stats[self.mode];
        s.played += 1;
        if won {
            s.won += 1;
            s.streak += 1;
            s.best = if s.best == 0 { secs } else { s.best.min(secs) };
            self.party = (!self.calm).then_some(self.now);
        } else {
            s.streak = 0;
            self.say("That was a mine. Press N for a new field.");
        }
        self.focus = None;
        self.all();
    }

    // --------------------------------------------------------------- Time

    /// Counts the time played; long pauses don't count.
    fn count(&mut self, now: u64) {
        self.now = now;
        self.played = true;
        if !self.home && !self.done && self.seen != 0 {
            self.active = self.active.saturating_add(now.saturating_sub(self.seen).min(45_000) as u32);
        }
        self.seen = now;
    }

    /// When to call [`App::tick`] next, in milliseconds. `None`: not at all.
    pub fn wait(&self) -> Option<u32> {
        if self.moving() || self.party.is_some() || self.finishing().is_some() {
            return Some(FRAME);
        }
        let mut next: Option<u64> = None;
        if let Some((_, end)) = self.toast {
            next = Some(end.saturating_sub(QUICK as u64));
        }
        if !self.hint.is_empty() {
            next = Some(next.map_or(self.hint_end, |n| n.min(self.hint_end)));
        }
        next.map(|n| n.saturating_sub(self.now).max(10) as u32)
    }

    /// How far along something is that began at `start`, 0 to 1.
    fn along(&self, start: u64, time: u32) -> f32 {
        if self.calm {
            return 1.0;
        }
        (self.shown.saturating_sub(start) as f32 / time as f32).min(1.0)
    }

    /// Whether anything but the feathers is on its way.
    fn moving(&self) -> bool {
        let on = |start: u64, time: u32| !self.calm && self.shown < start + time as u64;
        let toast = |(_, end): (&str, u64)| on(self.toast_at, POP) || !self.calm && self.now + QUICK as u64 >= end;
        !self.flights.is_empty()
            || !self.turning.is_empty()
            || !self.leaving.is_empty()
            || self.laid_at.is_some()
            || self.front_at.is_some()
            || self.toast.is_some_and(toast)
            || self.drag.as_ref().is_some_and(|d| d.moved && on(d.start, QUICK))
            || self.chosen.is_some() && on(self.chosen_at, QUICK)
            || self.hover.is_some() && on(self.hover_at, QUICK)
    }

    /// Everything that moves is drawn again where it was and where it is.
    fn touch_moving(&mut self) {
        if self.drag.as_ref().is_some_and(|d| d.moved) {
            self.touch_drag();
        }
        if let Some(i) = self.chosen {
            self.touch(self.tile_rect(i).grow(self.tile_rect(i).w * 0.5));
        }
        if let Some(a) = self.hover {
            self.touch_act(a);
        }
        if self.toast.is_some() {
            self.touch(self.toast_rect());
        }
        if self.laid_at.is_some() || self.front_at.is_some() {
            self.all();
        }
        let mut more: Vec<Rect> = self.leaving.iter().map(Leaving::area).collect();
        more.extend(self.turning.iter().map(|t| self.cell_rect(t.cell).grow(10.0 * self.s)));
        more.into_iter().for_each(|r| self.touch(r));
    }

    fn finishing(&self) -> Option<Move> {
        match &self.game {
            Game::Cards(t) if !self.done && t.moves > 0 && self.drag.is_none() => t.finish(),
            _ => None,
        }
    }

    pub fn tick(&mut self, now: u64) {
        self.now = now;
        let busy = self.moving();
        self.shown = now;
        if busy {
            self.touch_moving();
            let past = |start: u64, time: u32| now >= start + time as u64;
            self.turning.retain(|t| !past(t.start, OPEN));
            self.leaving.retain(|l| !past(l.start, LEAVE));
            self.laid_at = self.laid_at.filter(|t| !past(*t, LAY + 144 * LAY_GAP as u32));
            self.front_at = self.front_at.filter(|(t, _)| !past(*t, SHOW));
        }
        if self.party.is_some_and(|p| self.won() && now < p + SHEET_TIME as u64 + 200) {
            self.touch(self.sheet().grow(80.0 * self.s));
        }
        let mut flights = std::mem::take(&mut self.flights);
        for f in &mut flights {
            if let Some(r) = f.drawn.take() {
                self.touch_card(r);
            }
            if now >= f.start {
                let r = f.place(now);
                f.drawn = Some(r);
                self.touch_card(r);
            }
        }
        flights.retain(|f| now < f.start + f.time as u64);
        self.flights = flights;
        if self.flights.is_empty()
            && let Some(m) = self.finishing()
        {
            let before = self.slots();
            if let Game::Cards(t) = &mut self.game {
                t.play(m);
            }
            self.fly(before, 0);
            self.flights.iter_mut().for_each(|f| f.time = f.time.min(FINISH));
            self.check();
        }
        if self.toast.is_some_and(|(_, end)| now >= end) {
            self.toast = None;
            self.touch(self.toast_rect());
        }
        if !self.hint.is_empty() && now >= self.hint_end {
            self.clear_hint();
        }
        if let Some(start) = self.party {
            let t = now.saturating_sub(start) as f32 / 1000.0;
            for i in 0..FEATHERS {
                for back in [t, self.party_drawn(now)] {
                    let (x, y, k, _) = self.feather_at(i, back);
                    self.touch(Rect::new(x - 40.0 * k, y - 40.0 * k, 80.0 * k, 80.0 * k));
                }
            }
            if t > 4.2 {
                self.party = None;
                self.all();
            }
        }
    }
    /// A little before now: long enough to cover the last picture drawn.
    fn party_drawn(&self, now: u64) -> f32 {
        now.saturating_sub(self.party.unwrap_or(now)).saturating_sub(34) as f32 / 1000.0
    }

    fn feather_at(&self, i: usize, t: f32) -> (f32, f32, f32, f32) {
        let f = i as f32;
        let k = self.s * (0.7 + (f * 0.37).fract() * 0.6);
        let x = self.w * ((f * 0.618 + 0.1).fract()) + (t * 1.7 + f).sin() * 34.0 * self.s;
        let y = -60.0 * self.s + (t - (f * 0.29).fract() * 0.9) * self.h * (0.32 + (f * 0.53).fract() * 0.16);
        (x, y, k, 0.5 + (t * 1.7 + f).cos() * 0.6)
    }

    // --------------------------------------------------------------- Cards

    fn geo(&self) -> Geo {
        let s = self.s;
        let n = match &self.game {
            Game::Cards(t) if matches!(t.kind, Kind::Spider(_)) => 10.0,
            Game::Cards(t) if t.kind == Kind::FreeCell => 8.0,
            _ => 7.0,
        };
        let gap = 0.17;
        let wide = (self.w - 2.0 * S6 * s) / (n + (n - 1.0) * gap);
        let high = (self.h - (BAR + S6 + FOOT) * s) / (TALL / 100.0 * 4.3);
        let cw = wide.min(high).min(168.0 * s).max(20.0).floor();
        let ch = (cw * TALL / 100.0).floor();
        let step = (cw * (1.0 + gap)).min((self.w - 2.0 * S6 * s - cw) / (n - 1.0)).floor();
        let x = ((self.w - step * (n - 1.0) - cw) / 2.0).floor();
        let top = ((BAR + S6) * s).floor();
        Geo {
            cw,
            ch,
            x,
            step,
            top,
            row: top + ch + (ch * 0.17).floor(),
        }
    }

    /// Where an empty pile lies.
    fn base(&self, pile: usize) -> Rect {
        let g = self.geo();
        let Game::Cards(t) = &self.game else {
            return Rect::new(0.0, 0.0, 1.0, 1.0);
        };
        let (x, y) = match (t.kind, t.role(pile)) {
            (Kind::Klondike(_), Role::Column) => ((pile - 6) as f32, g.row),
            (Kind::Klondike(_), Role::Home) => ((pile + 1) as f32, g.top),
            (Kind::Klondike(_), _) => (pile as f32, g.top),
            (Kind::Spider(_), Role::Column) => ((pile - 9) as f32, g.row),
            (Kind::Spider(_), Role::Home) => ((pile - 1) as f32 * 0.62, g.top),
            (Kind::Spider(_), _) => (9.0, g.top),
            (_, Role::Column) => ((pile - 8) as f32, g.row),
            _ => (pile as f32, g.top),
        };
        Rect::new((g.x + x * g.step).floor(), y, g.cw, g.ch)
    }

    fn slots(&self) -> Vec<Slot> {
        let Game::Cards(t) = &self.game else { return Vec::new() };
        let mut out = Vec::with_capacity(104);
        for (pile, cards) in t.piles.iter().enumerate() {
            let base = self.base(pile);
            let mut rects = Vec::with_capacity(cards.len());
            match t.role(pile) {
                Role::Column => {
                    let step = |c: &Card| if crate::cards::up(*c) { 0.255 } else { 0.115 } * base.h;
                    let long: f32 = cards.iter().rev().skip(1).map(step).sum();
                    let room = self.h - FOOT * self.s - base.y - base.h;
                    let k = (room / long.max(1.0)).min(1.0);
                    let mut y = base.y;
                    for c in cards {
                        rects.push(Rect::new(base.x, y.floor(), base.w, base.h));
                        y += step(c) * k;
                    }
                }
                Role::Waste => {
                    for i in 0..cards.len() {
                        let k = (i + 3).saturating_sub(cards.len().max(3)) as f32;
                        rects.push(Rect::new(base.x + (k * base.w * 0.3).floor(), base.y, base.w, base.h));
                    }
                }
                Role::Stock if matches!(t.kind, Kind::Spider(_)) => {
                    for i in 0..cards.len() {
                        rects.push(Rect::new(
                            base.x - ((i / 10) as f32 * base.w * 0.13).floor(),
                            base.y,
                            base.w,
                            base.h,
                        ));
                    }
                }
                _ => rects.extend(cards.iter().map(|_| base)),
            }
            for (at, (card, mut rect)) in cards.iter().zip(rects).enumerate() {
                if let Some(d) = self.drag.as_ref().filter(|d| d.moved && d.pile == pile && at >= d.at) {
                    rect.x += d.to.0 - d.from.0;
                    rect.y += d.to.1 - d.from.1;
                }
                out.push(Slot {
                    pile,
                    at,
                    card: *card,
                    rect,
                });
            }
        }
        out
    }

    /// Where the next card on a pile is aimed at.
    fn end_of(&self, pile: usize) -> Rect {
        self.slots()
            .iter()
            .rev()
            .find(|s| s.pile == pile)
            .map_or(self.base(pile), |s| s.rect)
    }

    /// Sends every card that is no longer where it was on its way.
    fn fly(&mut self, before: Vec<Slot>, stagger: u32) {
        let held = self.held.take();
        // Some of what is in the air now may not land any more.
        for r in self
            .flights
            .iter()
            .flat_map(|f| [f.drawn, Some(f.to)])
            .flatten()
            .collect::<Vec<_>>()
        {
            self.touch_card(r);
        }
        let after = self.slots();
        let mut free: Vec<Option<Slot>> = before.into_iter().map(Some).collect();
        let mut old: Vec<Option<Slot>> = vec![None; after.len()];
        for (n, a) in after.iter().enumerate() {
            let same = |b: &Slot| b.pile == a.pile && b.at == a.at && b.card & !UP == a.card & !UP;
            if let Some(b) = free.iter_mut().find(|b| b.as_ref().is_some_and(same)) {
                old[n] = b.take();
            }
        }
        let mut order = 0;
        for (n, a) in after.iter().enumerate() {
            if old[n].is_none() {
                let same = |b: &Slot| b.card & !UP == a.card & !UP;
                old[n] = free.iter_mut().rev().find(|b| b.as_ref().is_some_and(same)).and_then(|b| b.take());
            }
            let Some(b) = old[n] else { continue };
            let was = (b.card != a.card).then_some(b.card);
            if b.rect == a.rect && was.is_none() {
                continue;
            }
            self.touch_card(b.rect);
            self.touch_card(a.rect);
            self.flights.retain(|f| (f.pile, f.at) != (a.pile, a.at));
            if self.calm {
                continue;
            }
            let far = (a.rect.x - b.rect.x).hypot(a.rect.y - b.rect.y) / self.s;
            // A card that is uncovered turns when the one on it has left.
            let wait = if far == 0.0 { 70 } else { order * stagger };
            self.flights.push(Flight {
                pile: a.pile,
                at: a.at,
                card: a.card,
                from: b.rect,
                to: a.rect,
                start: self.now + wait as u64,
                time: MOVE + (far * 0.09) as u32,
                drawn: Some(b.rect),
                lift: if held.is_some_and(|h| h & !UP == a.card & !UP) { 1.0 } else { 0.0 },
                was,
            });
            order += (far > 0.0) as u32;
        }
        self.flights
            .retain(|f| after.iter().any(|a| (a.pile, a.at, a.card) == (f.pile, f.at, f.card)));
        // What was picked up has moved on.
        if self.picked.take().is_some() {
            self.all();
        }
    }

    fn play(&mut self, m: Move) -> bool {
        self.clear_hint();
        let before = self.slots();
        self.drag = None;
        let ok = match &mut self.game {
            Game::Cards(t) => t.play(m),
            _ => false,
        };
        if ok {
            self.dropped = None;
        }
        self.fly(before, 0);
        self.check();
        ok
    }

    fn deal_more(&mut self) {
        self.clear_hint();
        let before = self.slots();
        let Game::Cards(t) = &mut self.game else { return };
        let spider = matches!(t.kind, Kind::Spider(_));
        if t.deal_more() {
            self.dropped = None;
            self.fly(before, if spider { STAGGER } else { 0 });
            self.check();
        } else if spider && !t.piles[0].is_empty() {
            self.say("Put a card in every empty column first.");
        }
    }

    fn card_at(&self, x: f32, y: f32) -> Option<(usize, Option<usize>)> {
        let Game::Cards(t) = &self.game else { return None };
        let hit = self.slots().iter().rev().find(|s| s.rect.has(x, y)).map(|s| (s.pile, Some(s.at)));
        hit.or_else(|| (0..t.piles.len()).find(|p| self.base(*p).has(x, y)).map(|p| (p, None)))
    }

    /// A click or Enter on a card: it goes where it fits best.
    fn send(&mut self, pile: usize, at: usize) {
        if let Game::Cards(t) = &self.game
            && let Some(to) = t.best(pile, at)
        {
            self.play(Move { from: pile, at, to });
        }
    }

    fn drop_on(&mut self, x: f32, y: f32) {
        let Some(d) = &self.drag else { return };
        let (from, at) = (d.pile, d.at);
        let slots = self.slots();
        let Some(card) = slots.iter().find(|s| s.pile == from && s.at == at).copied() else {
            return;
        };
        self.held = Some(card.card);
        let Game::Cards(t) = &self.game else { return };
        let best = (0..t.piles.len())
            .filter(|to| t.can_drop(Move { from, at, to: *to }))
            .map(|to| {
                let end = self.end_of(to);
                let under = end.has(x, y) as u8 as f32 * card.rect.w * card.rect.h;
                (end.overlap(&card.rect) + under, to)
            })
            .filter(|(o, _)| *o > 0.0)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        match best {
            Some((_, to)) => {
                self.play(Move { from, at, to });
            }
            None => {
                self.drag = None;
                self.fly(slots, 0);
            }
        }
    }

    // --------------------------------------------------- Mines and Mahjong

    fn cell_rect(&self, i: usize) -> Rect {
        let Game::Mines(f) = &self.game else {
            return Rect::new(0.0, 0.0, 1.0, 1.0);
        };
        let (top, s) = ((BAR + S4) * self.s, self.s);
        let room = (self.w - 2.0 * S6 * s, self.h - top - FOOT * s);
        let k = (room.0 / f.w as f32).min(room.1 / f.h as f32).min(58.0 * s).floor().max(8.0);
        let x = ((self.w - k * f.w as f32) / 2.0).floor();
        let y = (top + (room.1 - k * f.h as f32) / 2.0).floor();
        Rect::new(x + (i % f.w) as f32 * k, y + (i / f.w) as f32 * k, k, k)
    }

    /// What a square shows.
    fn square(&self, f: &Field, i: usize) -> Square {
        let over = f.over();
        match (f.open(i), f.flag(i), f.mine(i)) {
            (true, _, true) => Square::Mine { hit: f.hit == Some(i) },
            (true, ..) => Square::Open(f.count(i)),
            (_, true, false) if over => Square::Wrong,
            (_, true, _) => Square::Flag,
            (_, _, true) if over && f.hit.is_some() => Square::Mine { hit: false },
            _ => Square::Shut,
        }
    }

    fn step(&mut self, i: usize, flag: bool) {
        let Game::Mines(f) = &self.game else { return };
        let old: Vec<Square> = (0..f.w * f.h).map(|i| self.square(f, i)).collect();
        let Game::Mines(f) = &mut self.game else { return };
        if flag {
            f.mark(i);
        } else {
            f.step(i);
        }
        let Game::Mines(f) = &self.game else { return };
        let w = f.w;
        let pace = if f.hit.is_some() { 34.0 } else { 17.0 };
        let new: Vec<usize> = (0..old.len()).filter(|n| old[*n] != self.square(f, *n)).collect();
        for n in new {
            self.touch(self.cell_rect(n).grow(2.0));
            if self.calm {
                continue;
            }
            // Outwards from where it was pressed, like a ring in water.
            let far = ((n % w) as f32 - (i % w) as f32).hypot((n / w) as f32 - (i / w) as f32);
            self.turning.retain(|t| t.cell != n);
            self.turning.push(Turning {
                cell: n,
                was: old[n],
                start: self.now + (far * pace).min(700.0) as u64,
            });
        }
        self.check();
    }

    fn tile_rect(&self, i: usize) -> Rect {
        let Game::Tiles(w) = &self.game else {
            return Rect::new(0.0, 0.0, 1.0, 1.0);
        };
        let (cols, rows) = if w.layout == 0 { (12.0, 8.0) } else { (13.0, 6.0) };
        let (top, s) = ((BAR + S4) * self.s, self.s);
        let room = (self.w - 2.0 * S6 * s, self.h - top - FOOT * s);
        let tw = (room.0 / (cols + 0.6))
            .min(room.1 / ((rows + 0.6) * 1.28))
            .min(92.0 * s)
            .floor()
            .max(10.0);
        let th = (tw * 1.28).floor();
        let d = (tw * art::THICK).round();
        let x = ((self.w - tw * cols) / 2.0).floor();
        let y = (top + (room.1 - th * rows) / 2.0).floor();
        let p = w.spots[i];
        Rect::new(
            x + (p.x as f32 * tw / 2.0).floor() + p.z as f32 * d,
            y + (p.y as f32 * th / 2.0).floor() - p.z as f32 * d,
            tw,
            th,
        )
    }

    /// The chosen tile stands a little higher; `k` 0 to 1 is how much.
    fn raised(&self, i: usize, k: f32) -> Rect {
        let r = self.tile_rect(i);
        let by = (r.w * 0.09 * k).round();
        Rect::new(r.x + by, r.y - by, r.w, r.h)
    }

    /// Tiles from the lowest to the topmost; the left ones last, so that
    /// their faces hide their neighbours' sides.
    fn tile_order(&self) -> Vec<usize> {
        let Game::Tiles(w) = &self.game else { return Vec::new() };
        let mut v: Vec<usize> = (0..144).filter(|i| w.has(*i)).collect();
        v.sort_by_key(|i| (w.spots[*i].z, w.spots[*i].y, -w.spots[*i].x));
        v
    }

    fn choose(&mut self, i: usize) {
        self.clear_hint();
        let old = self.chosen;
        let Game::Tiles(w) = &mut self.game else { return };
        if !w.free(i) {
            return;
        }
        let tiles = w.tiles.clone();
        let free: Vec<bool> = (0..144).map(|n| w.free(n)).collect();
        match old {
            Some(o) if o == i => self.chosen = None,
            Some(o) if w.take(o, i) => {
                let new: Vec<usize> = (0..144).filter(|n| free[*n] != w.free(*n)).collect();
                self.chosen = None;
                self.dropped = None;
                // What becomes free brightens.
                for n in new {
                    self.touch(self.tile_rect(n).grow(self.tile_rect(n).w * 0.3));
                }
                let (a, b) = (self.raised(o, 1.0), self.tile_rect(i));
                let mid = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let side = if a.x > b.x { 0.5 } else { -0.5 };
                for (n, from, side) in [(o, a, side), (i, b, -side)] {
                    if !self.calm {
                        self.leaving.push(Leaving {
                            tile: tiles[n],
                            from,
                            to: (mid.0 + side * from.w, mid.1),
                            start: self.now,
                        });
                    }
                }
            }
            _ => {
                self.chosen = Some(i);
                self.chosen_at = self.now;
            }
        }
        for t in [Some(i), old].into_iter().flatten() {
            self.touch(self.tile_rect(t).grow(self.tile_rect(t).w * 0.5));
        }
        let stuck = matches!(&self.game, Game::Tiles(w) if !w.won() && w.hint().is_none());
        if stuck {
            self.say("No free pairs left. Shuffle, or undo a few.");
        }
        self.check();
    }

    fn shuffle(&mut self) {
        let Game::Tiles(w) = &mut self.game else { return };
        if self.done {
            return;
        }
        let ok = w.shuffle();
        self.laid_at = (ok && !self.calm).then_some(self.now);
        self.chosen = None;
        self.clear_hint();
        self.all();
        if !ok {
            self.say("The last tiles are stacked on each other. Undo a few moves.");
        }
    }

    // --------------------------------------------------------------- Input

    fn do_act(&mut self, act: Act) {
        match act {
            Act::Home => self.go_home(),
            Act::Open(g) => self.enter(self.last[g]),
            Act::Mode(m) if m != self.mode => self.enter(m),
            Act::Mode(_) => {}
            Act::Undo => self.undo(),
            Act::Hint => self.show_hint(),
            Act::Shuffle => self.shuffle(),
            Act::New => self.new_game(),
            Act::Color(c) => {
                self.color = c;
                self.all();
            }
            Act::Pile(0) if matches!(&self.game, Game::Cards(t) if t.role(0) == Role::Stock) => self.deal_more(),
            Act::Pile(_) => {}
            Act::Card(p, at) => self.send(p, at),
            Act::Cell(i) => self.step(i, false),
            Act::Tile(i) => self.choose(i),
        }
    }

    fn button_at(&self, x: f32, y: f32) -> Option<Act> {
        self.buttons()
            .iter()
            .find(|b| b.rect.has(x, y) && b.look != Look::Off)
            .map(|b| b.act)
    }

    pub fn mouse_down(&mut self, x: f32, y: f32, now: u64) {
        self.count(now);
        self.set_focus(None);
        if let Some(a) = self.button_at(x, y) {
            self.pressed = Some(a);
            self.touch_act(a);
            return;
        }
        if self.done || y < BAR * self.s {
            return;
        }
        // Cards still on their way are where they belong already.
        for f in std::mem::take(&mut self.flights) {
            self.touch_card(f.drawn.unwrap_or(f.to));
            self.touch_card(f.to);
        }
        match &self.game {
            Game::Cards(t) => match self.card_at(x, y) {
                Some((p, _)) if t.role(p) == Role::Stock => self.deal_more(),
                Some((p, Some(at))) if t.can_lift(p, at) => {
                    self.drag = Some(Drag {
                        pile: p,
                        at,
                        from: (x, y),
                        to: (x, y),
                        moved: false,
                        start: 0,
                    });
                }
                _ => {}
            },
            Game::Mines(f) => {
                if let Some(i) = (0..f.w * f.h).find(|i| self.cell_rect(*i).has(x, y)) {
                    self.step(i, false);
                }
            }
            Game::Tiles(_) => {
                if let Some(i) = self.tile_order().into_iter().rev().find(|i| self.tile_rect(*i).has(x, y)) {
                    self.choose(i);
                }
            }
            Game::None => {}
        }
    }

    pub fn mouse_move(&mut self, x: f32, y: f32, now: u64) {
        // Not counted as play: the mouse may only pass by.
        self.now = now;
        if self.drag.is_some() {
            let moving = self.drag.as_ref().is_some_and(|d| d.moved);
            let far = self
                .drag
                .as_ref()
                .is_some_and(|d| (x - d.from.0).hypot(y - d.from.1) > 5.0 * self.s);
            if !moving && !far {
                return;
            }
            self.clear_hint();
            self.touch_drag();
            if let Some(d) = &mut self.drag {
                if !d.moved {
                    d.start = self.now;
                }
                d.moved = true;
                d.to = (x, y);
            }
            self.touch_drag();
            return;
        }
        let over = self.button_at(x, y);
        if let (Some(Act::Open(g)), true) = (over, over != self.hover) {
            // The picture stays when the mouse goes on.
            self.show_front(g);
        }
        if over != self.hover {
            for a in [self.hover, over].into_iter().flatten() {
                self.touch_act(a);
            }
            self.hover = over;
            self.hover_at = self.now;
        }
    }
    fn show_front(&mut self, g: usize) {
        if self.front != g {
            self.front_at = (!self.calm).then_some((self.now, self.front));
            self.front = g;
            self.all();
        }
    }
    fn touch_drag(&mut self) {
        let Some(d) = &self.drag else { return };
        let (p, at) = (d.pile, d.at);
        let all = self
            .slots()
            .iter()
            .filter(|s| s.pile == p && s.at >= at)
            .map(|s| s.rect)
            .reduce(|a, b| a.union(&b));
        if let Some(r) = all {
            self.touch(r.grow(self.geo().cw * 0.26));
        }
    }

    pub fn mouse_up(&mut self, x: f32, y: f32, now: u64) {
        self.count(now);
        if let Some(a) = self.pressed.take() {
            self.touch_act(a);
            if self.button_at(x, y) == Some(a) {
                self.do_act(a);
            }
            return;
        }
        match &self.drag {
            Some(d) if d.moved => self.drop_on(x, y),
            Some(d) => {
                let (p, at) = (d.pile, d.at);
                self.drag = None;
                self.send(p, at);
            }
            None => {}
        }
    }

    /// Right click: a flag in Mines; anywhere else a card goes home.
    pub fn right_down(&mut self, x: f32, y: f32, now: u64) {
        self.count(now);
        if self.done || self.drag.is_some() {
            return;
        }
        if let Game::Mines(f) = &self.game
            && let Some(i) = (0..f.w * f.h).find(|i| self.cell_rect(*i).has(x, y))
        {
            self.step(i, true);
        }
    }

    pub fn mouse_leave(&mut self) {
        if let Some(a) = self.hover.take() {
            self.touch_act(a);
        }
    }
    /// The mouse was taken away in the middle of a drag.
    pub fn cancel(&mut self) {
        if self.drag.is_some() {
            let before = self.slots();
            self.drag = None;
            self.fly(before, 0);
        }
        if let Some(a) = self.pressed.take() {
            self.touch_act(a);
        }
    }

    pub fn key(&mut self, key: Key, now: u64) {
        self.count(now);
        if self.drag.is_some() {
            if key == Key::Esc {
                self.cancel();
            }
            return;
        }
        match key {
            Key::Left | Key::Right | Key::Up | Key::Down => self.walk(key),
            Key::Tab => {
                let all = self.spots();
                let i = all
                    .iter()
                    .position(|(_, a)| Some(*a) == self.focus)
                    .map_or(0, |i| (i + 1) % all.len().max(1));
                self.set_focus(all.get(i).map(|s| s.1));
            }
            Key::Enter => self.press(false),
            Key::Space => self.press(true),
            Key::Esc if self.picked.is_some() => {
                self.picked = None;
                self.all();
            }
            Key::Esc if !self.home => self.go_home(),
            Key::Undo => self.undo(),
            Key::Char('U') => self.undo(),
            Key::Char('H') => self.show_hint(),
            Key::Char('N') if !self.home => self.new_game(),
            Key::Char('D') => self.do_act(Act::Pile(0)),
            Key::Char('F') => {
                if let (Some(Act::Cell(i)), false) = (self.focus, self.done) {
                    self.step(i, true);
                }
            }
            Key::Char(c @ '1'..='5') if self.home => self.do_act(Act::Open(c as usize - '1' as usize)),
            _ => {}
        }
    }

    /// Enter plays what has focus. Space takes cards up, and puts them down
    /// on the next pile; in Mines it sets a flag.
    fn press(&mut self, space: bool) {
        let Some(act) = self.focus else {
            return self.walk(Key::Down);
        };
        let at = self.act_rect(act);
        match (act, self.picked) {
            (Act::Card(to, _) | Act::Pile(to), Some((from, at))) => {
                self.picked = None;
                self.all();
                self.play(Move { from, at, to });
            }
            (Act::Card(p, at), None) if space => {
                self.picked = Some((p, at));
                self.all();
            }
            (Act::Cell(i), _) if space => self.step(i, true),
            _ => self.do_act(act),
        }
        // The place may be gone; stay as near to it as possible.
        let all = self.spots();
        if !all.iter().any(|(_, a)| *a == act) {
            let (x, y) = at.map_or((self.w / 2.0, self.h / 2.0), |r| r.mid());
            let near = all.iter().min_by(|a, b| {
                let d = |r: &Rect| (r.mid().0 - x).hypot(r.mid().1 - y);
                d(&a.0).total_cmp(&d(&b.0))
            });
            self.set_focus(near.map(|n| n.1));
        }
    }

    fn walk(&mut self, key: Key) {
        let all = self.spots();
        let Some(from) = self.focus.and_then(|f| all.iter().find(|(_, a)| *a == f)) else {
            // Start in the game, not in the bar.
            let first = all.iter().find(|(r, _)| self.home || r.y > BAR * self.s).or(all.first());
            return self.set_focus(first.map(|f| f.1));
        };
        let (x, y) = from.0.mid();
        let to = all
            .iter()
            .filter(|(_, a)| *a != from.1)
            .filter_map(|(r, a)| {
                let (dx, dy) = (r.mid().0 - x, r.mid().1 - y);
                let (along, aside) = match key {
                    Key::Left => (-dx, dy),
                    Key::Right => (dx, dy),
                    Key::Up => (-dy, dx),
                    _ => (dy, dx),
                };
                (along > 1.0).then_some((along + aside.abs() * 2.5, *a))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, a)) = to {
            self.set_focus(Some(a));
        }
    }

    /// Everything the keyboard can reach.
    fn spots(&self) -> Vec<(Rect, Act)> {
        let mut out: Vec<(Rect, Act)> = self
            .buttons()
            .iter()
            .filter(|b| b.look != Look::Off)
            .map(|b| (b.rect, b.act))
            .collect();
        if self.done {
            return out;
        }
        match &self.game {
            Game::Cards(t) => {
                let slots = self.slots();
                for p in 0..t.piles.len() {
                    let mine: Vec<&Slot> = slots.iter().filter(|s| s.pile == p).collect();
                    let lifts: Vec<&&Slot> = mine.iter().filter(|s| t.can_lift(p, s.at)).collect();
                    for (i, s) in lifts.iter().enumerate() {
                        // What shows of a card that others lie on.
                        let h = lifts.get(i + 1).map_or(s.rect.h, |n| n.rect.y - s.rect.y);
                        out.push((Rect::new(s.rect.x, s.rect.y, s.rect.w, h), Act::Card(p, s.at)));
                    }
                    if lifts.is_empty() {
                        out.push((mine.last().map_or(self.base(p), |s| s.rect), Act::Pile(p)));
                    }
                }
            }
            Game::Mines(f) => out.extend((0..f.w * f.h).map(|i| (self.cell_rect(i), Act::Cell(i)))),
            Game::Tiles(w) => out.extend((0..144).filter(|i| w.free(*i)).map(|i| (self.tile_rect(i), Act::Tile(i)))),
            Game::None => {}
        }
        out
    }

    fn act_rect(&self, act: Act) -> Option<Rect> {
        self.spots().iter().find(|(_, a)| *a == act).map(|(r, _)| *r)
    }
    fn touch_act(&mut self, act: Act) {
        if let Some(r) = self.act_rect(act) {
            self.touch(r.grow(8.0 * self.s));
        }
    }
    fn set_focus(&mut self, to: Option<Act>) {
        for a in [self.focus, to].into_iter().flatten() {
            self.touch_act(a);
        }
        if let Some(Act::Open(g)) = to {
            self.show_front(g);
        }
        self.focus = to;
    }

    // ------------------------------------------------------------- Buttons

    fn bar_changed(&mut self) {
        self.touch(Rect::new(0.0, 0.0, self.w, BAR * self.s));
        // The count at the foot of the table.
        self.touch(Rect::new(0.0, self.h - FOOT * self.s, 260.0 * self.s, FOOT * self.s));
    }

    /// Minimise, maximise and close, from the left.
    fn caption(&self, i: usize) -> Rect {
        let w = CAPTION * self.s;
        Rect::new(self.w - w * (3 - i) as f32, 0.0, w, BAR * self.s)
    }
    pub fn part_at(&self, x: f32, y: f32) -> Part {
        if y >= BAR * self.s {
            return Part::Inside;
        }
        for (i, p) in [Part::Min, Part::Max, Part::Close].into_iter().enumerate() {
            if self.caption(i).has(x, y) {
                return p;
            }
        }
        if self.button_at(x, y).is_some() { Part::Inside } else { Part::Grip }
    }
    /// Which of the window's own three buttons the mouse is on.
    pub fn over_part(&mut self, part: Option<Part>) {
        let part = part.filter(|p| matches!(p, Part::Min | Part::Max | Part::Close));
        if part != self.part {
            self.part = part;
            self.touch(self.caption(0).union(&self.caption(2)));
        }
    }

    fn sheet(&self) -> Rect {
        let (w, h) = (372.0 * self.s, 338.0 * self.s);
        Rect::new(((self.w - w) / 2.0).floor(), ((self.h + BAR * self.s - h) / 2.0).floor(), w, h)
    }
    fn won(&self) -> bool {
        self.done && !matches!(&self.game, Game::Mines(f) if f.hit.is_some())
    }

    fn name_width(&self) -> f32 {
        let name = GAMES[game_of(self.mode)].0;
        (width(HEADING.0, HEADING.1 * self.s, name) + S6 * self.s).ceil()
    }

    fn buttons(&self) -> Vec<Button> {
        let s = self.s;
        let mut out = Vec::new();
        let mut add = |rect, label, act, look| out.push(Button { rect, label, act, look });
        if self.home {
            for g in 0..5 {
                add(self.row(g), "", Act::Open(g), Look::Quiet);
            }
            let d = SWATCH * s;
            for i in 0..TABLES.len() {
                let at = Rect::new(self.left() + i as f32 * (d + S2 * s), self.h - d - S8 * s, d, d);
                add(at, "", Act::Color(i), if i == self.color { Look::Chosen } else { Look::Quiet });
            }
            return out;
        }
        if self.won() {
            let r = self.sheet();
            let (y, h) = (r.y + r.h - (CONTROL + S6) * s, CONTROL * s);
            let half = (r.w - (2.0 * S6 + S2) * s) / 2.0;
            add(Rect::new(r.x + S6 * s, y, half, h), "New game", Act::New, Look::Strong);
            add(
                Rect::new(r.x + (S6 + S2) * s + half, y, half, h),
                "All games",
                Act::Home,
                Look::Quiet,
            );
            return out;
        }
        let wide = |label: &str| (width(LABEL.0, LABEL.1 * s, label) + 2.0 * S3 * s).ceil();
        let h = BAR * s;
        add(Rect::new(0.0, 0.0, HOME * s, h), "", Act::Home, Look::Quiet);
        let mut x = HOME * s + self.name_width();
        let (_, first, names) = GAMES[game_of(self.mode)];
        if names.len() > 1 {
            for (i, n) in names.iter().enumerate() {
                let look = if first + i == self.mode { Look::Chosen } else { Look::Quiet };
                add(Rect::new(x, 0.0, wide(n), h), n, Act::Mode(first + i), look);
                x += wide(n);
            }
        }
        let mut right: Vec<(&'static str, Act, Look)> = vec![("New game", Act::New, Look::Quiet)];
        if !matches!(self.game, Game::Mines(_)) {
            right.push(("Hint", Act::Hint, Look::Quiet));
            if matches!(self.game, Game::Tiles(_)) {
                right.push(("Shuffle", Act::Shuffle, Look::Quiet));
            }
            right.push(("Undo", Act::Undo, if self.can_undo() { Look::Quiet } else { Look::Off }));
        }
        let mut x = self.caption(0).x - S2 * s;
        for (label, act, look) in right {
            x -= wide(label);
            add(Rect::new(x, 0.0, wide(label), h), label, act, look);
        }
        out
    }

    // The start menu: a list on the left, the picture of one game beside it.
    fn left(&self) -> f32 {
        (self.w * 0.07).clamp(48.0 * self.s, 120.0 * self.s).floor()
    }
    fn row(&self, g: usize) -> Rect {
        let s = self.s;
        let w = (self.w * 0.33).clamp(272.0 * s, 400.0 * s).floor();
        let high = (TITLE_ROOM + ROW * 5.0) * s;
        let free = self.h - BAR * s - (SWATCH + S8 * 2.0) * s - high;
        let top = BAR * s + (free * 0.5).max(0.0) + TITLE_ROOM * s;
        Rect::new(self.left(), (top + g as f32 * ROW * s).floor(), w, ROW * s)
    }

    // ------------------------------------------------------------- Drawing

    pub fn draw(&self, c: &mut Canvas) {
        c.cloth(TABLES[self.color].0);
        if self.home {
            self.draw_home(c);
        } else {
            self.draw_foot(c);
            match &self.game {
                Game::Cards(t) => self.draw_cards(c, t),
                Game::Mines(f) => self.draw_mines(c, f),
                Game::Tiles(w) => {
                    for (n, i) in self.tile_order().into_iter().enumerate() {
                        let mut r = self.tile_rect(i);
                        let mut fade = 1.0;
                        if self.chosen == Some(i) {
                            r = self.raised(i, soft(self.along(self.chosen_at, QUICK)));
                        }
                        if let Some(start) = self.laid_at {
                            // Laid from the bottom layer up.
                            let k = self.along(start + n as u64 * LAY_GAP, LAY);
                            fade = (k * 2.0).min(1.0);
                            r.y -= ((1.0 - soft(k)) * 26.0 * self.s).round();
                        }
                        art::tile(c, r, w.tiles[i], w.free(i), self.chosen == Some(i), fade);
                    }
                    for l in &self.leaving {
                        let k = self.along(l.start, LEAVE);
                        let fade = 1.0 - ((k - 0.55) / 0.45).max(0.0);
                        art::tile(c, l.place(k), l.tile, true, false, fade);
                    }
                }
                Game::None => {}
            }
            for r in &self.hint {
                art::glow(c, *r, self.s);
            }
        }
        if let (Some(start), true) = (self.party, self.won()) {
            let t = self.shown.saturating_sub(start) as f32 / 1000.0;
            for i in 0..FEATHERS {
                let (x, y, k, a) = self.feather_at(i, t);
                if c.hides(Rect::new(x - 38.0 * k, y - 38.0 * k, 76.0 * k, 76.0 * k)) {
                    continue;
                }
                let color = [MARK, PAPER, art::RED][i % 3];
                art::feather(c, Place::at(x, y, k).turn(a), color, mix(color, 0xFF00_0000, 0.35));
            }
        }
        if self.won() {
            let k = self.party.map_or(1.0, |start| self.along(start, SHEET_TIME));
            if k < 1.0 {
                let m = (40.0 * self.s).ceil();
                let r = self.sheet().grow(m);
                if !c.hides(r.grow(m)) {
                    let i = c.stamp(art::PICTURE + 100 + self.active, r.w as i32, r.h as i32, |c| {
                        self.draw_sheet(
                            c,
                            Rect {
                                x: m,
                                y: m,
                                ..self.sheet()
                            },
                        );
                    });
                    let size = 0.92 + 0.08 * soft(k);
                    let (w, h) = (r.w * size, r.h * size);
                    let y = r.y + (r.h - h) / 2.0 + (1.0 - soft(k)) * 24.0 * self.s;
                    c.put_in(i, Rect::new(r.x + (r.w - w) / 2.0, y, w, h), (k * 1.6).min(1.0));
                }
            } else {
                self.draw_sheet(c, self.sheet());
            }
        }
        if let Some((text, end)) = self.toast {
            let s = self.s;
            let w = width(BODY.0, BODY.1 * s, text) + 2.0 * S6 * s;
            // Up from below the edge, and down again.
            let left = end.saturating_sub(self.shown) as f32 / QUICK as f32;
            let gone = if self.calm { 0.0 } else { (1.0 - left).max(0.0) };
            let away = (1.0 - soft(self.along(self.toast_at, POP))).max(gone * gone);
            let y = self.h - (CONTROL + S6) * s + (CONTROL + S6 * 2.0) * s * away;
            let r = Rect::new(((self.w - w) / 2.0).floor(), y.round(), w, CONTROL * s);
            c.shadow(r, R_PAPER * s, 14.0 * s, 4.0 * s, 0.4);
            c.round(r, R_PAPER * s, PAPER);
            self.line(c, BODY, r, 0.5, text, ON_PAPER);
        }
        self.draw_bar(c);
        if let Some(r) = self.focus.and_then(|a| self.act_rect(a)) {
            let k = self.s;
            let r = if r.y < 1.0 { r.grow(-3.0 * k) } else { r.grow(3.0 * k) };
            c.frame(r, 6.0 * k, 2.5 * k, MARK);
        }
    }

    /// One line of text in the middle of `r`'s height; `side` 0 to 1 is
    /// left to right.
    fn line(&self, c: &mut Canvas, style: Style, r: Rect, side: f32, text: &str, color: Color) {
        let size = style.1 * self.s;
        let w = width(style.0, size, text);
        // Capitals are about seven tenths of the size high.
        c.text(
            style.0,
            size,
            (r.x + (r.w - w) * side).round(),
            (r.y + r.h / 2.0 + size * 0.35).round(),
            text,
            color,
        );
    }

    fn draw_button(&self, c: &mut Canvas, b: &Button) {
        if c.hides(b.rect) {
            return;
        }
        let s = self.s;
        let (over, down) = (self.hover == Some(b.act), self.pressed == Some(b.act));
        if self.won() {
            let (fill, text) = match (b.look, over) {
                (Look::Strong, true) => (INK_HOVER, PAPER),
                (Look::Strong, false) => (ON_PAPER, PAPER),
                (_, true) => (PAPER_HOVER, ON_PAPER),
                _ => (0, ON_PAPER),
            };
            c.round(b.rect, R_PAPER * s, fill);
            if b.look != Look::Strong {
                c.frame(b.rect, R_PAPER * s, s, PAPER_LINE);
            }
            return self.line(c, LABEL, b.rect, 0.5, b.label, text);
        }
        if down {
            c.round(b.rect, 0.0, PRESS);
        } else if over {
            let k = self.along(self.hover_at, QUICK);
            c.round(b.rect, 0.0, alpha(HOVER, ((HOVER >> 24) as f32 * k) as u8));
        }
        if b.act == Act::Home {
            let (x, y) = b.rect.mid();
            return art::feather(c, Place::at(x, y, 0.33 * s).turn(0.3), TEXT, TEXT2);
        }
        let text = match b.look {
            Look::Off => OFF,
            Look::Chosen => TEXT,
            _ => TEXT2,
        };
        self.line(c, LABEL, b.rect, 0.5, b.label, text);
        if b.look == Look::Chosen {
            let r = b.rect;
            c.round(Rect::new(r.x + S3 * s, r.y + r.h - 3.0 * s, r.w - 2.0 * S3 * s, 3.0 * s), 0.0, MARK);
        }
    }

    /// Title bar and tools in one.
    fn draw_bar(&self, c: &mut Canvas) {
        let s = self.s;
        let bar = Rect::new(0.0, 0.0, self.w, BAR * s);
        if c.hides(bar) {
            return;
        }
        if !self.home {
            c.round(bar, 0.0, TABLES[self.color].1);
            if !self.won() {
                let name = Rect::new(HOME * s, 0.0, self.w, BAR * s);
                self.line(c, HEADING, name, 0.0, GAMES[game_of(self.mode)].0, TEXT);
                for b in self.buttons() {
                    self.draw_button(c, &b);
                }
            }
        }
        let k = 5.0 * s;
        let thin = s.max(1.0);
        for (i, part) in [Part::Min, Part::Max, Part::Close].into_iter().enumerate() {
            let r = self.caption(i);
            if self.part == Some(part) {
                c.round(r, 0.0, if part == Part::Close { CLOSE } else { HOVER });
            }
            let (x, y) = (r.mid().0.floor(), r.mid().1.floor());
            match part {
                Part::Min => c.round(Rect::new(x - k, y, k * 2.0, thin), 0.0, TEXT),
                Part::Max if self.maximised => {
                    let d = 2.0 * s;
                    c.frame(Rect::new(x - k, y - k + d, k * 2.0 - d, k * 2.0 - d), 1.5 * s, thin, TEXT);
                    let old = c.clip(Rect::new(x - k + d, y - k, k * 2.0, d));
                    c.frame(Rect::new(x - k + d, y - k, k * 2.0 - d, k * 2.0 - d), 1.5 * s, thin, TEXT);
                    c.unclip(old);
                    let old = c.clip(Rect::new(x + k - d, y - k, d, k * 2.0 - d));
                    c.frame(Rect::new(x - k + d, y - k, k * 2.0 - d, k * 2.0 - d), 1.5 * s, thin, TEXT);
                    c.unclip(old);
                }
                Part::Max => c.frame(Rect::new(x - k, y - k, k * 2.0, k * 2.0), 1.5 * s, thin, TEXT),
                _ => {
                    for d in [-1.0, 1.0] {
                        let line = Path::stroke(&[(x - k * d, y - k), (x + k * d, y + k)], thin * 1.1);
                        c.fill(&line, Place::at(0.0, 0.0, 1.0), TEXT);
                    }
                }
            }
        }
    }

    /// What is left to do, at the foot of the table.
    fn draw_foot(&self, c: &mut Canvas) {
        let s = self.s;
        let r = Rect::new(S4 * s, self.h - FOOT * s, 240.0 * s, FOOT * s);
        if c.hides(r) {
            return;
        }
        let text = match &self.game {
            Game::Cards(t) if t.moves == 0 => return,
            Game::Cards(t) => count(t.moves, " move", " moves"),
            Game::Mines(f) if f.left() < 0 => String::from("Too many flags"),
            Game::Mines(f) => count(f.left() as u32, " mine left", " mines left"),
            Game::Tiles(w) => count(w.left() as u32, " tile left", " tiles left"),
            Game::None => return,
        };
        self.line(c, LABEL, r, 0.0, &text, TEXT2);
    }

    fn draw_cards(&self, c: &mut Canvas, t: &Table) {
        for p in 0..t.piles.len() {
            let r = self.base(p);
            let sign = match (t.kind, t.role(p)) {
                (Kind::Klondike(_), Role::Home) => Some((p - 2) as u8),
                (Kind::FreeCell, Role::Home) => Some((p - 4) as u8),
                (Kind::Klondike(_), Role::Stock) => Some(9),
                (Kind::Klondike(_), Role::Waste) => continue,
                (Kind::Spider(_), Role::Home) if p > 1 => continue,
                _ => None,
            };
            if !c.hides(r) {
                art::slot(c, r, sign);
            }
        }
        let slots = self.slots();
        let flying = |s: &Slot| self.flights.iter().any(|f| (f.pile, f.at) == (s.pile, s.at));
        let dragged = |s: &Slot| self.drag.as_ref().is_some_and(|d| d.moved && d.pile == s.pile && s.at >= d.at);
        let still: Vec<&Slot> = slots.iter().filter(|s| !flying(s) && !dragged(s)).collect();
        for (i, s) in still.iter().enumerate() {
            // The part the next card on the pile leaves open.
            let next = still.get(i + 1).filter(|n| n.pile == s.pile);
            if let Some(n) = next {
                if n.rect == s.rect {
                    continue;
                }
                let g = s.rect.w * 0.1;
                let (dx, dy) = (n.rect.x - s.rect.x, n.rect.y - s.rect.y);
                let open = if dy > 0.0 {
                    Rect::new(s.rect.x - g, s.rect.y - g, s.rect.w + 2.0 * g, dy + 2.0 * g)
                } else if dx > 0.0 {
                    Rect::new(s.rect.x - g, s.rect.y - g, dx + 2.0 * g, s.rect.h + 2.0 * g)
                } else {
                    s.rect.grow(g)
                };
                let old = c.clip(open);
                art::card(c, s.rect, s.card, 0.0);
                c.unclip(old);
            } else {
                art::card(c, s.rect, s.card, 0.0);
            }
            if self.picked.is_some_and(|(p, at)| p == s.pile && s.at >= at) {
                c.round(s.rect, 7.0 * s.rect.w / 100.0, alpha(MARK, 0x50));
            }
        }
        for f in &self.flights {
            if self.shown >= f.start {
                f.draw(c, self.shown);
            } else if f.from == f.to {
                art::card(c, f.from, f.was.unwrap_or(f.card), 0.0);
            }
        }
        let lift = self.drag.as_ref().map_or(0.0, |d| soft(self.along(d.start, QUICK)));
        for s in slots.iter().filter(|s| dragged(s)) {
            art::card(c, s.rect, s.card, lift);
        }
    }

    fn draw_mines(&self, c: &mut Canvas, f: &Field) {
        for i in 0..f.w * f.h {
            let r = self.cell_rect(i);
            if c.hides(r.grow(10.0 * self.s)) {
                continue;
            }
            let is = self.square(f, i);
            let Some(t) = self.turning.iter().find(|t| t.cell == i) else {
                art::square(c, r, is, 1.0, 1.0);
                continue;
            };
            let k = self.along(t.start, OPEN);
            match (t.was, is) {
                _ if k == 0.0 => art::square(c, r, t.was, 1.0, 1.0),
                // A flag is stuck in or pulled out: the square gives a little.
                (Square::Shut, Square::Flag) | (Square::Flag, Square::Shut) => {
                    art::square(c, r, is, 1.0 + 0.12 * (k * std::f32::consts::PI).sin(), 1.0);
                }
                // A lid that shrinks away from what is under it.
                _ => {
                    art::square(c, r, is, 1.0, 1.0);
                    art::square(c, r, t.was, 1.0 - 0.45 * k * k, 1.0 - k * k);
                }
            }
        }
    }

    /// The result, with its corner at `r`: it is also drawn on its way in.
    fn draw_sheet(&self, c: &mut Canvas, r: Rect) {
        let s = self.s;
        if c.hides(r.grow(40.0 * s)) {
            return;
        }
        c.shadow(r, R_PAPER * s, 36.0 * s, 12.0 * s, 0.5);
        c.round(r, R_PAPER * s, PAPER);
        let secs = (self.active / 1000).max(1);
        let stat = self.stats[self.mode];
        let inner = Rect::new(r.x + S6 * s, r.y, r.w - 2.0 * S6 * s, r.h);
        let head = Rect::new(inner.x, r.y + S6 * s, inner.w, 44.0 * s);
        let text = String::from("Won in ") + &clock(secs);
        self.line(c, TITLE, head, 0.0, &text, ON_PAPER);
        let moves = match &self.game {
            Game::Cards(t) => t.moves,
            Game::Tiles(w) => w.moves,
            _ => 0,
        };
        let mut rows = Vec::new();
        if moves > 0 {
            rows.push(("Moves", moves.to_string()));
        }
        rows.push((
            "Fastest",
            if stat.best == secs {
                String::from("This one")
            } else {
                clock(stat.best)
            },
        ));
        rows.push(("Games won", stat.won.to_string() + " of " + &stat.played.to_string()));
        rows.push(("In a row", stat.streak.to_string()));
        for (i, (label, value)) in rows.iter().enumerate() {
            let row = Rect::new(inner.x, r.y + (84.0 + i as f32 * 40.0) * s, inner.w, 40.0 * s);
            if i > 0 {
                c.round(Rect::new(row.x, row.y, row.w, s.max(1.0)), 0.0, PAPER_LINE);
            }
            self.line(c, BODY, row, 0.0, label, ON_PAPER2);
            self.line(c, BODY, row, 1.0, value, ON_PAPER);
        }
        let home = self.sheet();
        for mut b in self.buttons() {
            b.rect.x += r.x - home.x;
            b.rect.y += r.y - home.y;
            self.draw_button(c, &b);
        }
    }

    fn draw_home(&self, c: &mut Canvas) {
        let s = self.s;
        let first = self.row(0);
        let head = Rect::new(first.x, first.y - TITLE_ROOM * s, self.w, 64.0 * s);
        self.line(c, DISPLAY, head, 0.0, "Plumedeck", TEXT);
        let k = self.front_at.map_or(1.0, |(start, _)| self.along(start, SHOW));
        for (g, (name, ..)) in GAMES.iter().enumerate() {
            let r = self.row(g);
            if c.hides(r.grow(40.0 * s)) {
                continue;
            }
            c.round(Rect::new(r.x, r.y, r.w, s.max(1.0)), 0.0, LINE);
            let here = self.front == g;
            let by = match self.front_at {
                _ if here => soft(k),
                Some((_, last)) if last == g => 1.0 - soft(k),
                _ => 0.0,
            } * 38.0
                * s;
            let at = Rect::new(r.x + by, r.y, r.w - by, r.h);
            self.line(c, NAME, at, 0.0, name, if here { TEXT } else { TEXT2 });
            let modes = GAMES[g].1..GAMES[g].1 + GAMES[g].2.len();
            let won: u32 = modes.map(|m| self.stats[m].won).sum();
            let text = if self.saves[self.last[g]].is_some() {
                String::from("Continue")
            } else if won > 0 {
                won.to_string() + " won"
            } else {
                continue;
            };
            self.line(c, LABEL, at, 1.0, &text, TEXT2);
        }
        // The feather glides from one name to the other.
        let y = |g: usize| self.row(g).mid().1;
        let from = y(self.front_at.map_or(self.front, |(_, last)| last));
        let q = Place::at(first.x + 13.0 * s, from + (y(self.front) - from) * soft(k), 0.42 * s);
        let sway = 0.5 * (k * std::f32::consts::PI).sin();
        art::feather(c, q.turn(1.25 - sway), MARK, mix(MARK, 0xFF00_0000, 0.35));
        for b in self.buttons() {
            if let Act::Color(i) = b.act {
                let r = b.rect;
                c.round(r, R_PAPER * s, mix(TABLES[i].0, 0xFFFF_FFFF, 0.16));
                let chosen = b.look == Look::Chosen;
                let color = if chosen || self.hover == Some(b.act) { TEXT } else { LINE };
                c.frame(r, R_PAPER * s, if chosen { 2.5 } else { 1.0 } * s, color);
            }
        }
        let x = first.x + first.w + S8 * s;
        let area = Rect::new(x, BAR * s, self.w - x - S6 * s, self.h - (BAR + S6) * s);
        let area = Rect::new(area.x.floor(), area.y.floor(), area.w.floor(), area.h.floor());
        let picture = |c: &mut Canvas, g: usize, by: f32, fade: f32| {
            if c.hides(area.grow(60.0 * s)) {
                return;
            }
            let i = c.scene(art::PICTURE + (self.color * 8 + g) as u32, area.w as i32, area.h as i32, |c| {
                c.cloth(TABLES[self.color].0);
                still_life(c, g, Rect { x: 0.0, y: 0.0, ..area });
            });
            c.put(i, (area.x + by).round() as i32, area.y as i32, fade);
        };
        let old = c.clip(area);
        if let Some((_, last)) = self.front_at {
            picture(c, last, -46.0 * s * k, 1.0 - k);
        }
        picture(c, self.front, 46.0 * s * (1.0 - soft(k)), k);
        c.unclip(old);
        let foot = Rect::new(0.0, self.h - (SWATCH + S8) * s, self.w - S6 * s, SWATCH * s);
        self.line(c, LABEL, foot, 1.0, concat!("Version ", env!("CARGO_PKG_VERSION")), TEXT2);
    }
}

/// Room under the cards for the count.
const FOOT: f32 = 36.0;
/// The feather that leads back to all games.
const HOME: f32 = 52.0;
/// The start menu's title with the space under it, and its cloth samples.
const TITLE_ROOM: f32 = 96.0;
const SWATCH: f32 = 28.0;
const FEATHERS: usize = 18;

fn count(n: u32, one: &str, many: &str) -> String {
    n.to_string() + if n == 1 { one } else { many }
}

fn clock(secs: u32) -> String {
    let (m, s) = (secs / 60, secs % 60);
    let pad = if s < 10 { ":0" } else { ":" };
    m.to_string() + pad + &s.to_string()
}

/// Quick away, gentle down.
fn soft(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

impl Flight {
    fn at(&self, now: u64) -> f32 {
        (now.saturating_sub(self.start) as f32 / self.time as f32).min(1.0)
    }
    fn place(&self, now: u64) -> Rect {
        let e = soft(self.at(now));
        let at = |a: f32, b: f32| (a + (b - a) * e).round();
        Rect::new(at(self.from.x, self.to.x), at(self.from.y, self.to.y), self.to.w, self.to.h)
    }
    fn draw(&self, c: &mut Canvas, now: u64) {
        use std::f32::consts::PI;
        let t = self.at(now);
        // Up over the others, and down on its place.
        let lift = (0.75 * (t * PI).sin()).max(self.lift * (1.0 - t));
        match self.was {
            Some(was) => {
                let open = (t * PI).cos().abs().max(0.02);
                art::turned_card(c, self.place(now), if t < 0.5 { was } else { self.card }, lift, open);
            }
            None => art::card(c, self.place(now), self.card, lift),
        }
    }
}

impl Leaving {
    fn place(&self, k: f32) -> Rect {
        let e = soft((k / 0.7).min(1.0));
        let at = |a: f32, b: f32| (a + (b - a) * e).round();
        Rect::new(at(self.from.x, self.to.0), at(self.from.y, self.to.1), self.from.w, self.from.h)
    }
    fn area(&self) -> Rect {
        let to = Rect::new(self.to.0, self.to.1, self.from.w, self.from.h);
        self.from.union(&to).grow(self.from.w * 0.4)
    }
}

/// The large picture beside the start menu.
fn still_life(c: &mut Canvas, g: usize, r: Rect) {
    if c.hides(r) {
        return;
    }
    let (x, y) = r.mid();
    // Each fills its place without touching the edge.
    let size = (r.w * [0.88, 0.9, 0.96, 0.96, 0.96][g]).min(r.h * [0.92, 0.8, 0.92, 0.92, 0.92][g]);
    let card = |suit: u8, rank: u8| (suit * 13 + rank) | UP;
    // A card turned by `a`, with a shadow that leans the same way.
    let lay = |c: &mut Canvas, cx: f32, cy: f32, a: f32, w: f32, what: Card| {
        let u = w / 100.0;
        let p = Place::at(x + cx * size, y + cy * size, u).turn(a).shift(-50.0, -TALL / 2.0);
        for (d, k) in [(5.0, 0x14), (3.0, 0x1C), (1.2, 0x2A)] {
            let q = Place::at(0.0, d * u, 1.0).then(p);
            c.fill(
                &Path::new().round(Rect::new(-d, -d, 100.0 + 2.0 * d, TALL + 2.0 * d), 6.0 + d),
                q,
                alpha(0, k),
            );
        }
        art::card_on(c, p, what);
    };
    match g {
        0 => {
            // A hand, held from below.
            let hand = [card(3, 9), card(2, 10), card(1, 11), card(0, 12), card(1, 0)];
            for (i, what) in hand.into_iter().enumerate() {
                let a = (i as f32 - 2.0) * 0.23;
                let far = 0.6;
                lay(c, a.sin() * far, 0.56 - a.cos() * far, a, size * 0.37, what);
            }
        }
        1 => {
            for (col, n, a) in [(-0.27, 6, -0.05), (0.25, 5, 0.04)] {
                for i in 0..n {
                    let what = match (n, i) {
                        (6, 0 | 1) => 0,
                        (6, i) => card(1, 12 - i),
                        (_, i) => card(0, 12 - i),
                    };
                    let k = (i as f32 - n as f32 / 2.0) * 0.125;
                    lay(c, col - a * k, k + 0.02, a, size * 0.4, what);
                }
            }
        }
        2 => {
            for (i, (cx, cy, a)) in [(-0.23, -0.2, -0.22), (0.2, -0.24, 0.16), (-0.18, 0.2, 0.12), (0.24, 0.17, -0.14)]
                .into_iter()
                .enumerate()
            {
                lay(c, cx, cy, a, size * 0.38, card([0, 1, 3, 2][i], 0));
            }
        }
        3 => {
            const FIELD: [&str; 6] = ["##F1..", "#321..", "F2....", "#2.111", "#212M#", "##F###"];
            let q = (size * 0.135).floor();
            let (left, top) = ((x - q * 3.0).round(), (y - q * 3.0).round());
            for (row, line) in FIELD.iter().enumerate() {
                for (col, ch) in line.bytes().enumerate() {
                    let what = match ch {
                        b'#' => Square::Shut,
                        b'F' => Square::Flag,
                        b'M' => Square::Mine { hit: false },
                        b'.' => Square::Open(0),
                        n => Square::Open((n - b'0') as usize),
                    };
                    art::square(c, Rect::new(left + col as f32 * q, top + row as f32 * q, q, q), what, 1.0, 1.0);
                }
            }
        }
        _ => {
            let w = (size * 0.185).floor();
            let h = (w * 1.28).floor();
            let d = (w * art::THICK).round();
            let low = [27u8, 12, 20, 34, 5, 31, 0, 23, 15, 39, 28, 9];
            for (i, t) in low.into_iter().enumerate() {
                let (col, row) = (3 - i % 4, i / 4);
                let at = Rect::new((x + (col as f32 - 2.0) * w).round(), (y + (row as f32 - 1.5) * h).round(), w, h);
                art::tile(c, at, t, true, false, 1.0);
            }
            for (i, t) in [18u8, 9, 32, 33].into_iter().enumerate() {
                let (col, row) = (1 - i % 2, i / 2);
                let at = Rect::new(
                    (x + (col as f32 - 1.0) * w).round() + d,
                    (y + (row as f32 - 1.0) * h).round() - d,
                    w,
                    h,
                );
                art::tile(c, at, t, true, false, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn app(w: i32, h: i32) -> App {
        let mut a = App::new(5);
        a.resize(w, h, 1.0);
        a
    }
    fn picture(a: &App) -> Canvas {
        let mut c = Canvas::new(a.w as i32, a.h as i32);
        a.draw(&mut c);
        c
    }
    fn settle(a: &mut App, now: &mut u64) {
        for _ in 0..4000 {
            match a.wait() {
                Some(FRAME) => *now += 15,
                _ => return,
            }
            a.tick(*now);
        }
        panic!("it never comes to rest");
    }

    /// Presses anything anywhere, thousands of times, in every game. What
    /// was drawn piece by piece must equal the whole drawn at once.
    #[test]
    #[allow(clippy::needless_range_loop, clippy::collapsible_if)]
    fn wild_play_never_breaks_and_draws_right() {
        for g in 0..5 {
            for m in 0..GAMES[g].2.len() {
                let mut a = app(620, 420);
                let mut rng = Rng::new((g * 10 + m) as u32);
                let mut now = 1000;
                a.do_act(Act::Mode(GAMES[g].1 + m));
                if g == 0 && m == 0 {
                    a.enter(0);
                }
                let mut c = Canvas::new(620, 420);
                for n in 0..400 {
                    now += rng.below(60) as u64;
                    let (x, y) = (rng.below(620) as f32, 60.0 + rng.below(360) as f32);
                    match rng.below(12) {
                        0..=3 => {
                            a.mouse_down(x, y, now);
                            a.mouse_up(x, y, now + 5);
                        }
                        4 | 5 => {
                            a.mouse_down(x, y, now);
                            for _ in 0..3 {
                                a.mouse_move(rng.below(620) as f32, rng.below(420) as f32, now);
                            }
                            a.mouse_up(rng.below(620) as f32, rng.below(420) as f32, now + 9);
                        }
                        6 => a.right_down(x, y, now),
                        7 => a.show_hint(),
                        8 => a.undo(),
                        9 => a.key([Key::Left, Key::Right, Key::Up, Key::Down][rng.below(4)], now),
                        10 => a.key([Key::Enter, Key::Space, Key::Tab][rng.below(3)], now),
                        _ if n % 7 == 0 => a.new_game(),
                        _ => a.mouse_move(x, rng.below(420) as f32, now),
                    }
                    if a.home {
                        a.enter(GAMES[g].1 + m);
                    }
                    a.tick(now + 10);
                    now += 10;
                    let pieces = a.take_damage();
                    for r in pieces {
                        c.turn(r);
                        a.draw(&mut c);
                    }
                    c.whole();
                    if n % 20 == 0 {
                        let fresh = picture(&a);
                        let bad = (0..c.px.len()).find(|i| {
                            [0, 8, 16]
                                .iter()
                                .any(|s| ((c.px[*i] >> s) & 255).abs_diff((fresh.px[*i] >> s) & 255) > 3)
                        });
                        if bad.is_some() {
                            if let Ok(dir) = std::env::var("PLUME_SHOTS") {
                                crate::art::tests::write(&c, &format!("{dir}/bad-pieces.ppm"));
                                crate::art::tests::write(&fresh, &format!("{dir}/bad-whole.ppm"));
                            }
                        }
                        assert!(
                            bad.is_none(),
                            "game {g} mode {m} step {n}: pixel {:?}",
                            bad.map(|i| (i % 620, i / 620))
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_whole_game_by_keyboard_and_hints_ends_in_a_win() {
        let mut won = 0;
        for seed in 0..60 {
            let mut a = App::new(seed);
            a.resize(900, 640, 1.0);
            let mut now = 1000;
            a.enter(0);
            settle(&mut a, &mut now);
            for _ in 0..400 {
                now += 100;
                let Game::Cards(t) = &a.game else { panic!() };
                match t.hint() {
                    Hint::Move(m) => {
                        a.focus = Some(Act::Card(m.from, m.at));
                        a.key(Key::Space, now);
                        assert_eq!(a.picked, Some((m.from, m.at)));
                        a.focus = Some(Act::Pile(m.to));
                        a.key(Key::Enter, now);
                    }
                    Hint::Deal => a.key(Key::Char('D'), now),
                    Hint::Nothing => break,
                }
                settle(&mut a, &mut now);
                if a.done {
                    break;
                }
            }
            if a.done {
                won += 1;
                assert_eq!((a.stats[0].won, a.stats[0].played, a.stats[0].streak), (1, 1, 1));
                assert!(a.stats[0].best > 0 && a.game_bytes().is_none());
            }
        }
        assert!(won > 5, "{won}");
    }

    #[test]
    fn dragging_moves_and_a_miss_comes_back() {
        let mut a = app(900, 640);
        let mut now = 1000;
        a.enter(5);
        settle(&mut a, &mut now);
        let slots = a.slots();
        let last = slots.iter().rev().find(|s| s.pile == 8).unwrap();
        let (x, y) = last.rect.mid();
        let cell = a.base(0).mid();
        for (to, moved) in [((x, a.h - 2.0), false), (cell, true)] {
            a.mouse_down(x, y, now);
            a.mouse_move(to.0, to.1, now);
            a.mouse_up(to.0, to.1, now + 50);
            settle(&mut a, &mut now);
            let Game::Cards(t) = &a.game else { panic!() };
            assert_eq!(t.piles[0].len(), moved as usize);
        }
    }

    #[test]
    fn games_are_kept_and_a_new_game_can_be_taken_back() {
        let mut a = app(900, 640);
        a.enter(3);
        a.deal_more();
        let Game::Cards(t) = &a.game else { panic!() };
        let piles = t.piles.clone();
        a.stats[3].streak = 4;
        a.new_game();
        assert_eq!(a.stats[3].streak, 0);
        a.undo();
        assert_eq!(a.stats[3].streak, 4);
        a.color = 2;
        a.enter(7);
        a.step(20, false);
        let b = a.save();
        let mut n = App::new(9);
        n.resize(900, 640, 1.0);
        n.load(&b).unwrap();
        assert!(!n.home && n.mode == 7 && n.color == 2);
        assert!(matches!(&n.game, Game::Mines(f) if f.started()));
        n.enter(3);
        assert!(matches!(&n.game, Game::Cards(t) if t.piles == piles));
        // Any cut or changed file must be survived.
        for i in 0..b.len() {
            let _ = App::new(1).load(&b[..i]);
            let mut bad = b.clone();
            bad[i] ^= 0x5A;
            let mut x = App::new(1);
            x.resize(400, 300, 1.0);
            let _ = x.load(&bad);
        }
    }

    #[test]
    fn at_rest_nothing_runs() {
        for m in 0..MODES {
            let mut a = app(900, 640);
            let mut now = 1000;
            a.enter(m);
            settle(&mut a, &mut now);
            a.take_damage();
            assert_eq!(a.wait(), None, "mode {m}");
            assert!(a.take_damage().is_empty());
        }
    }

    #[test]
    fn nothing_in_the_bar_overlaps_at_the_smallest_size() {
        for scale in [1.0, 1.5, 2.0] {
            for m in 0..MODES {
                let mut a = App::new(1);
                a.resize((MIN.0 as f32 * scale) as i32, (MIN.1 as f32 * scale) as i32, scale);
                a.enter(m);
                let b = a.buttons();
                for (i, p) in b.iter().enumerate() {
                    assert!(p.rect.x >= 0.0 && p.rect.x + p.rect.w <= a.caption(0).x, "mode {m}");
                    assert!(b[i + 1..].iter().all(|q| p.rect.overlap(&q.rect) == 0.0), "mode {m}");
                }
            }
        }
    }

    #[test]
    fn the_bar_holds_the_window() {
        let mut a = app(1000, 700);
        assert_eq!(a.part_at(300.0, 20.0), Part::Grip);
        a.enter(0);
        assert_eq!(a.part_at(20.0, 20.0), Part::Inside, "the way back to all games");
        assert_eq!(a.part_at(500.0, 20.0), Part::Grip);
        assert_eq!(a.part_at(500.0, 200.0), Part::Inside);
        for (x, p) in [(870.0, Part::Min), (930.0, Part::Max), (999.0, Part::Close)] {
            assert_eq!(a.part_at(x, 0.0), p);
        }
    }

    /// Every animation as numbered pictures, 30 a second: PLUME_FILM=dir.
    #[test]
    fn film() {
        let Ok(dir) = std::env::var("PLUME_FILM") else { return };
        let mut n = 0;
        let mut now = 1000;
        let mut a = app(1000, 680);
        let mut run = |a: &mut App, now: &mut u64, ms: u64| {
            for _ in 0..ms / 33 {
                *now += 33;
                a.tick(*now);
                crate::art::tests::write(&picture(a), &format!("{dir}/{n:04}.ppm"));
                n += 1;
            }
        };
        a.tick(now);
        run(&mut a, &mut now, 400);
        for g in [1, 4] {
            a.now = now;
            a.show_front(g);
            run(&mut a, &mut now, 700);
        }
        a.now = now;
        a.enter(0);
        run(&mut a, &mut now, 1100);
        for _ in 0..12 {
            a.now = now;
            let next = match &a.game {
                Game::Cards(t) => t.hint(),
                _ => Hint::Nothing,
            };
            match next {
                Hint::Move(m) => {
                    a.play(m);
                }
                Hint::Deal => a.deal_more(),
                _ => {}
            }
            run(&mut a, &mut now, 430);
        }
        a.now = now;
        a.enter(7);
        run(&mut a, &mut now, 200);
        a.now = now;
        a.step(120, false);
        run(&mut a, &mut now, 900);
        let Game::Mines(f) = &a.game else { panic!() };
        let mine = (0..256).find(|i| f.mine(*i)).unwrap();
        a.now = now;
        a.step(mine, false);
        run(&mut a, &mut now, 1300);
        a.now = now;
        a.enter(9);
        run(&mut a, &mut now, 1100);
        for _ in 0..4 {
            let Game::Tiles(w) = &a.game else { panic!() };
            let (p, q) = w.hint().unwrap();
            a.now = now;
            a.choose(p);
            run(&mut a, &mut now, 240);
            a.now = now;
            a.choose(q);
            run(&mut a, &mut now, 460);
        }
        a.now = now;
        a.enter(0);
        run(&mut a, &mut now, 900);
        a.done = true;
        a.active = 192_000;
        a.stats[0] = Stat {
            played: 9,
            won: 6,
            streak: 3,
            best: 171,
        };
        a.party = Some(now);
        run(&mut a, &mut now, 2600);
    }

    /// How long the frames of real play take: PLUME_BENCH=1 cargo test
    /// --release bench -- --nocapture
    #[test]
    fn bench() {
        if std::env::var_os("PLUME_BENCH").is_none() {
            return;
        }
        for (w, h, scale) in [(1200, 800, 1.0), (1920, 1040, 1.0), (2560, 1400, 1.25)] {
            let mut c = Canvas::new(1, 1);
            let mut frame = |a: &mut App| {
                let start = std::time::Instant::now();
                let mut px = 0;
                for r in a.take_damage() {
                    let (l, t) = (r.x.floor().max(0.0) as i32, r.y.floor().max(0.0) as i32);
                    let (rr, b) = ((r.x + r.w).ceil().min(a.w) as i32, (r.y + r.h).ceil().min(a.h) as i32);
                    let rows = (BLOCK as i32 / (rr - l)).max(1);
                    let mut y = t;
                    while y < b {
                        let to = (y + rows).min(b);
                        c.turn_to(a.w as i32, a.h as i32, [l, y, rr, to]);
                        a.draw(&mut c);
                        px += (rr - l) * (to - y);
                        y = to;
                    }
                }
                (start.elapsed().as_secs_f32() * 1000.0, px as f32 / 1000.0)
            };
            let show = |name: &str, times: &[(f32, f32)]| {
                let mut t: Vec<f32> = times.iter().map(|t| t.0).collect();
                t.sort_by(f32::total_cmp);
                let px = times.iter().map(|t| t.1).sum::<f32>() / times.len() as f32;
                println!(
                    "{w}x{h} {name:<18} middle {:5.1} ms  worst {:5.1} ms  {px:6.0}k px  {} frames",
                    t[t.len() / 2],
                    t[t.len() - 1],
                    t.len()
                );
            };
            let mut a = App::new(5);
            a.resize(w, h, scale);
            let mut now = 1000;
            show("start menu", &[frame(&mut a)]);
            for (mode, name) in [(0, "Solitaire"), (4, "Spider"), (5, "FreeCell")] {
                a.now = now;
                a.enter(mode);
                let mut t = Vec::new();
                while a.wait() == Some(FRAME) {
                    now += 7;
                    a.tick(now);
                    t.push(frame(&mut a));
                }
                show(&format!("{name} deal"), &t);
                a.all();
                show(&format!("{name} whole"), &[frame(&mut a)]);
                let s = *a
                    .slots()
                    .iter()
                    .rev()
                    .find(|s| matches!(&a.game, Game::Cards(t) if t.role(s.pile) == Role::Column))
                    .unwrap();
                let (x, y) = s.rect.mid();
                a.mouse_down(x, y, now);
                let mut t = Vec::new();
                for i in 0..100 {
                    a.mouse_move(x - i as f32 * 5.0, y + (i as f32 * 0.2).sin() * 60.0, now);
                    t.push(frame(&mut a));
                }
                show(&format!("{name} drag"), &t);
                a.mouse_up(1.0, a.h - 1.0, now);
                let mut t = Vec::new();
                while a.wait() == Some(FRAME) {
                    now += 7;
                    a.tick(now);
                    t.push(frame(&mut a));
                }
                show(&format!("{name} back"), &t);
            }
            a.enter(9);
            show("Mahjong whole", &[frame(&mut a)]);
            let (p, q) = match &a.game {
                Game::Tiles(w) => w.hint().unwrap(),
                _ => panic!(),
            };
            a.choose(p);
            show("Mahjong choose", &[frame(&mut a)]);
            a.choose(q);
            show("Mahjong take", &[frame(&mut a)]);
            a.enter(8);
            show("Mines whole", &[frame(&mut a)]);
            a.step(200, false);
            show("Mines open", &[frame(&mut a)]);
        }
    }

    /// Pictures of every screen, to look at: PLUME_SHOTS=dir.
    #[test]
    fn shots() {
        let Ok(dir) = std::env::var("PLUME_SHOTS") else { return };
        let save = |a: &App, name: &str| crate::art::tests::write(&picture(a), &format!("{dir}/{name}.ppm"));
        let mut now = 1000;
        let mut a = app(1200, 800);
        a.stats[2].won = 3;
        a.enter(5);
        a.go_home();
        save(&a, "home");
        for (m, name) in [
            (0, "solitaire"),
            (3, "spider"),
            (5, "freecell"),
            (7, "mines"),
            (9, "moon"),
            (10, "hills"),
        ] {
            a.color = m % 3;
            a.enter(m);
            settle(&mut a, &mut now);
            for _ in 0..14 {
                let next = match &a.game {
                    Game::Cards(t) => t.hint(),
                    _ => Hint::Nothing,
                };
                match next {
                    Hint::Move(m) => {
                        a.play(m);
                    }
                    Hint::Deal => a.deal_more(),
                    _ => {}
                }
                settle(&mut a, &mut now);
            }
            if m == 7 {
                a.step(100, false);
                let Game::Mines(f) = &a.game else { panic!() };
                let near: Vec<usize> = (0..256).filter(|i| f.mine(*i) && f.near(*i).any(|n| f.open(n))).take(9).collect();
                near.into_iter().for_each(|i| a.step(i, true));
            }
            if m >= 9 {
                for _ in 0..12 {
                    let Game::Tiles(w) = &mut a.game else { panic!() };
                    let (p, q) = w.hint().unwrap();
                    w.take(p, q);
                }
                a.show_hint();
            }
            save(&a, name);
        }
        a.enter(0);
        settle(&mut a, &mut now);
        a.done = true;
        a.active = 192_000;
        a.stats[0] = Stat {
            played: 9,
            won: 6,
            streak: 3,
            best: 171,
        };
        a.party = Some(now - 1800);
        save(&a, "won");
        let mut a = app(MIN.0, MIN.1);
        save(&a, "home-small");
        a.enter(9);
        save(&a, "moon-small");
        a.enter(4);
        settle(&mut a, &mut now);
        save(&a, "spider-small");
    }
}
