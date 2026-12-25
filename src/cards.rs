//! The rules of the three card games. Nothing here draws anything.

use crate::rng::Rng;

/// 0..52: suit * 13 + rank, plus [`UP`] when the face shows.
pub type Card = u8;
pub const UP: u8 = 0x40;

pub fn rank(c: Card) -> u8 {
    (c & 0x3F) % 13
}
/// 0 spades, 1 hearts, 2 clubs, 3 diamonds.
pub fn suit(c: Card) -> u8 {
    (c & 0x3F) / 13
}
pub fn red(c: Card) -> bool {
    suit(c) % 2 == 1
}
pub fn up(c: Card) -> bool {
    c & UP != 0
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Draws one or three cards.
    Klondike(u8),
    /// One, two or four suits.
    Spider(u8),
    FreeCell,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Stock,
    Waste,
    Cell,
    Home,
    Column,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move {
    pub from: usize,
    /// The first card that moves; everything on it comes along.
    pub at: usize,
    pub to: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hint {
    Move(Move),
    Deal,
    Nothing,
}

#[derive(Clone)]
pub struct Table {
    pub kind: Kind,
    pub seed: u32,
    pub piles: Vec<Vec<Card>>,
    pub moves: u32,
    past: Vec<Box<[u8]>>,
}

impl Table {
    pub fn deal(kind: Kind, seed: u32) -> Self {
        let mut deck: Vec<Card> = match kind {
            Kind::Spider(n) => (0..104u8)
                .map(|i| {
                    let s = (i / 13) % n;
                    // One suit: spades. Two: spades and hearts.
                    s * 13 + i % 13
                })
                .collect(),
            _ => (0..52).collect(),
        };
        Rng::new(seed).shuffle(&mut deck);
        let count = match kind {
            Kind::Klondike(_) => 13,
            Kind::Spider(_) => 19,
            Kind::FreeCell => 16,
        };
        let mut piles = vec![Vec::new(); count];
        match kind {
            Kind::Klondike(_) => {
                for c in 0..7 {
                    for r in 0..=c {
                        piles[6 + c].push(deck.pop().unwrap() | if r == c { UP } else { 0 });
                    }
                }
                piles[0] = deck;
            }
            Kind::Spider(_) => {
                for i in 0..54 {
                    piles[9 + i % 10].push(deck.pop().unwrap() | if i >= 44 { UP } else { 0 });
                }
                piles[0] = deck;
            }
            Kind::FreeCell => {
                for (i, c) in deck.into_iter().enumerate() {
                    piles[8 + i % 8].push(c | UP);
                }
            }
        }
        Self {
            kind,
            seed,
            piles,
            moves: 0,
            past: Vec::new(),
        }
    }

    pub fn role(&self, pile: usize) -> Role {
        match (self.kind, pile) {
            (Kind::FreeCell, 0..=3) => Role::Cell,
            (Kind::FreeCell, 4..=7) => Role::Home,
            (Kind::FreeCell, _) => Role::Column,
            (_, 0) => Role::Stock,
            (Kind::Klondike(_), 1) => Role::Waste,
            (Kind::Klondike(_), 2..=5) => Role::Home,
            (Kind::Spider(_), 1..=8) => Role::Home,
            _ => Role::Column,
        }
    }

    pub fn piles_of(&self, role: Role) -> impl Iterator<Item = usize> + '_ {
        (0..self.piles.len()).filter(move |p| self.role(*p) == role)
    }

    /// Whether `b` may lie on `a` within a run that moves together.
    fn runs(&self, a: Card, b: Card) -> bool {
        up(a)
            && up(b)
            && rank(a) == rank(b) + 1
            && match self.kind {
                Kind::Spider(_) => suit(a) == suit(b),
                _ => red(a) != red(b),
            }
    }

    pub fn can_lift(&self, pile: usize, at: usize) -> bool {
        let p = &self.piles[pile];
        if at >= p.len() || !up(p[at]) {
            return false;
        }
        match self.role(pile) {
            Role::Stock => false,
            Role::Home => matches!(self.kind, Kind::Klondike(_)) && at + 1 == p.len(),
            Role::Waste | Role::Cell => at + 1 == p.len(),
            Role::Column => p[at..].windows(2).all(|w| self.runs(w[0], w[1])),
        }
    }

    pub fn can_drop(&self, m: Move) -> bool {
        if m.from == m.to || !self.can_lift(m.from, m.at) {
            return false;
        }
        let card = self.piles[m.from][m.at];
        let count = self.piles[m.from].len() - m.at;
        let top = self.piles[m.to].last().copied();
        match self.role(m.to) {
            Role::Stock | Role::Waste => false,
            Role::Cell => count == 1 && top.is_none(),
            Role::Home => {
                // Spider takes whole runs away by itself.
                !matches!(self.kind, Kind::Spider(_))
                    && count == 1
                    && match top {
                        // Each suit has a place of its own, marked with its sign.
                        None => rank(card) == 0 && Some(m.to) == self.piles_of(Role::Home).nth(suit(card) as usize),
                        Some(t) => suit(t) == suit(card) && rank(card) == rank(t) + 1,
                    }
            }
            Role::Column => {
                let fits = match (self.kind, top) {
                    (Kind::Klondike(_), None) => rank(card) == 12,
                    (_, None) => true,
                    (Kind::Spider(_), Some(t)) => up(t) && rank(t) == rank(card) + 1,
                    (_, Some(t)) => self.runs(t, card),
                };
                fits && (self.kind != Kind::FreeCell || count <= self.room(m.to))
            }
        }
    }

    /// How many cards FreeCell lets through at once to column `to`.
    pub fn room(&self, to: usize) -> usize {
        let cells = self.piles_of(Role::Cell).filter(|p| self.piles[*p].is_empty()).count();
        let columns = self
            .piles_of(Role::Column)
            .filter(|p| *p != to && self.piles[*p].is_empty())
            .count();
        (cells + 1) << columns
    }

    fn keep(&mut self) {
        let now = self.pack();
        self.past.push(now);
        self.moves += 1;
    }

    pub fn play(&mut self, m: Move) -> bool {
        if !self.can_drop(m) {
            return false;
        }
        self.keep();
        let cards = self.piles[m.from].split_off(m.at);
        self.piles[m.to].extend(cards);
        self.settle();
        true
    }

    /// Turns over what lies free and takes finished Spider runs away.
    fn settle(&mut self) {
        for p in 0..self.piles.len() {
            if self.role(p) != Role::Column {
                continue;
            }
            if matches!(self.kind, Kind::Spider(_)) {
                let n = self.piles[p].len();
                if n >= 13 {
                    let run = &self.piles[p][n - 13..];
                    if up(run[0]) && rank(run[0]) == 12 && run.windows(2).all(|w| self.runs(w[0], w[1])) {
                        let run = self.piles[p].split_off(n - 13);
                        let home = (1..9).find(|h| self.piles[*h].is_empty()).unwrap();
                        self.piles[home] = run;
                    }
                }
            }
            if let Some(c) = self.piles[p].last_mut() {
                *c |= UP;
            }
        }
    }

    /// Whether the stock can be used now; Spider wants no empty column.
    pub fn can_deal(&self) -> bool {
        match self.kind {
            Kind::Klondike(_) => !self.piles[0].is_empty() || !self.piles[1].is_empty(),
            Kind::Spider(_) => !self.piles[0].is_empty() && self.piles_of(Role::Column).all(|p| !self.piles[p].is_empty()),
            Kind::FreeCell => false,
        }
    }

    pub fn deal_more(&mut self) -> bool {
        if !self.can_deal() {
            return false;
        }
        self.keep();
        match self.kind {
            Kind::Klondike(n) => {
                if self.piles[0].is_empty() {
                    let mut back = std::mem::take(&mut self.piles[1]);
                    back.reverse();
                    back.iter_mut().for_each(|c| *c &= !UP);
                    self.piles[0] = back;
                } else {
                    for _ in 0..n {
                        if let Some(c) = self.piles[0].pop() {
                            self.piles[1].push(c | UP);
                        }
                    }
                }
            }
            _ => {
                for p in 9..19 {
                    if let Some(c) = self.piles[0].pop() {
                        self.piles[p].push(c | UP);
                    }
                }
                self.settle();
            }
        }
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(p) = self.past.pop() else { return false };
        self.piles = unpack(&p).unwrap_or_default();
        self.moves += 1;
        true
    }

    pub fn won(&self) -> bool {
        let home: usize = self.piles_of(Role::Home).map(|p| self.piles[p].len()).sum();
        home == self.piles.iter().map(Vec::len).sum()
    }

    /// Whether the card under `at` already holds it in place.
    fn placed(&self, m: Move) -> bool {
        let p = &self.piles[m.from];
        self.role(m.from) == Role::Column && m.at > 0 && self.runs(p[m.at - 1], p[m.at])
    }

    /// Where a click sends these cards.
    pub fn best(&self, from: usize, at: usize) -> Option<usize> {
        if !self.can_lift(from, at) {
            return None;
        }
        let card = self.piles[from][at];
        (0..self.piles.len())
            .filter(|to| self.can_drop(Move { from, at, to: *to }))
            .filter_map(|to| {
                let top = self.piles[to].last().copied();
                let score = match (self.role(to), top) {
                    (Role::Home, _) => 5,
                    (Role::Column, Some(t)) if suit(t) == suit(card) => 4,
                    (Role::Column, Some(_)) => 3,
                    // From one empty column to another changes nothing.
                    (Role::Column, None) if at == 0 && self.role(from) == Role::Column => return None,
                    (Role::Column, None) => 2,
                    (Role::Cell, _) if self.role(from) != Role::Cell => 1,
                    _ => return None,
                };
                Some((score, to))
            })
            .max_by_key(|(s, to)| (*s, std::cmp::Reverse(*to)))
            .map(|(_, to)| to)
    }

    pub fn hint(&self) -> Hint {
        let mut best: Option<(i32, Move)> = None;
        for from in 0..self.piles.len() {
            if self.role(from) == Role::Home {
                continue;
            }
            for at in 0..self.piles[from].len() {
                if !self.can_lift(from, at) {
                    continue;
                }
                for to in 0..self.piles.len() {
                    let m = Move { from, at, to };
                    if !self.can_drop(m) {
                        continue;
                    }
                    let p = &self.piles[from];
                    let column = self.role(from) == Role::Column;
                    let uncovers = column && at > 0 && !up(p[at - 1]);
                    let empties = column && at == 0;
                    let top = self.piles[to].last().copied();
                    let score = match (self.role(to), top) {
                        (Role::Home, _) => 100,
                        _ if self.placed(m) => continue,
                        (Role::Column, Some(t)) => {
                            let same = matches!(self.kind, Kind::Spider(_)) && suit(t) == suit(p[at]);
                            let gains = uncovers || empties || same || !column || self.kind == Kind::FreeCell;
                            if !gains && !matches!(self.kind, Kind::Spider(_)) {
                                continue;
                            }
                            // A Spider card that only swaps one parent for an equal one.
                            if matches!(self.kind, Kind::Spider(_))
                                && at > 0
                                && up(p[at - 1])
                                && rank(p[at - 1]) == rank(p[at]) + 1
                                && !same
                            {
                                continue;
                            }
                            40 + 30 * same as i32 + 20 * uncovers as i32 + 10 * empties as i32
                        }
                        (Role::Column, None) if empties => continue,
                        (Role::Column, None) => 20 + 20 * uncovers as i32,
                        (Role::Cell, _) if column && at + 1 == p.len() => 5,
                        _ => continue,
                    };
                    if best.is_none_or(|(s, _)| score > s) {
                        best = Some((score, m));
                    }
                }
            }
        }
        match best {
            Some((_, m)) => Hint::Move(m),
            None if self.can_deal() => Hint::Deal,
            None => Hint::Nothing,
        }
    }

    /// The next card to put away when nothing can go wrong any more.
    pub fn finish(&self) -> Option<Move> {
        let sure = match self.kind {
            Kind::Spider(_) => false,
            Kind::Klondike(_) => self.piles[0].is_empty() && self.piles[1].is_empty() && self.piles.iter().flatten().all(|c| up(*c)),
            Kind::FreeCell => self
                .piles_of(Role::Column)
                .all(|p| self.piles[p].windows(2).all(|w| rank(w[0]) > rank(w[1]))),
        };
        if !sure || self.won() {
            return None;
        }
        (0..self.piles.len())
            .filter(|p| self.role(*p) != Role::Home && !self.piles[*p].is_empty())
            .find_map(|from| {
                let at = self.piles[from].len() - 1;
                self.piles_of(Role::Home)
                    .map(|to| Move { from, at, to })
                    .find(|m| self.can_drop(*m))
            })
    }

    fn pack(&self) -> Box<[u8]> {
        let mut out = Vec::with_capacity(130);
        for p in &self.piles {
            out.push(p.len() as u8);
            out.extend(p);
        }
        out.into()
    }

    pub fn save(&self) -> Vec<u8> {
        let mut out = self.seed.to_le_bytes().to_vec();
        out.extend(self.moves.to_le_bytes());
        out.extend(self.pack().iter());
        out
    }

    /// A saved game; anything that isn't a whole, sensible deck is refused.
    pub fn load(kind: Kind, b: &[u8]) -> Option<Self> {
        let seed = u32::from_le_bytes(b.get(..4)?.try_into().ok()?);
        let moves = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?);
        let piles = unpack(&b[8..])?;
        let mut fresh = Self::deal(kind, seed);
        let deck = |p: &[Vec<Card>]| {
            let mut all: Vec<u8> = p.iter().flatten().map(|c| c & !UP).collect();
            all.sort_unstable();
            all
        };
        if piles.len() != fresh.piles.len() || deck(&piles) != deck(&fresh.piles) {
            return None;
        }
        fresh.piles = piles;
        fresh.moves = moves;
        Some(fresh)
    }
}

fn unpack(mut b: &[u8]) -> Option<Vec<Vec<Card>>> {
    let mut piles = Vec::new();
    while let Some((n, rest)) = b.split_first() {
        let n = *n as usize;
        piles.push(rest.get(..n)?.to_vec());
        b = &rest[n..];
    }
    Some(piles)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [Kind; 6] = [
        Kind::Klondike(1),
        Kind::Klondike(3),
        Kind::Spider(1),
        Kind::Spider(2),
        Kind::Spider(4),
        Kind::FreeCell,
    ];

    fn deck(t: &Table) -> Vec<u8> {
        let mut v: Vec<u8> = t.piles.iter().flatten().map(|c| c & !UP).collect();
        v.sort_unstable();
        v
    }

    fn table(kind: Kind, piles: &[(usize, &[u8])]) -> Table {
        let mut t = Table::deal(kind, 1);
        t.piles.iter_mut().for_each(Vec::clear);
        for (p, cards) in piles {
            t.piles[*p] = cards.to_vec();
        }
        t
    }
    fn c(suit: u8, rank: u8) -> Card {
        (suit * 13 + rank) | UP
    }

    #[test]
    fn deals_are_whole_and_repeatable() {
        for k in KINDS {
            let (a, b) = (Table::deal(k, 7), Table::deal(k, 7));
            assert_eq!(a.piles, b.piles);
            assert_ne!(a.piles, Table::deal(k, 8).piles);
            let n = if matches!(k, Kind::Spider(_)) { 104 } else { 52 };
            assert_eq!(deck(&a).len(), n);
        }
        let t = Table::deal(Kind::Klondike(1), 3);
        assert_eq!(t.piles[0].len(), 24);
        assert_eq!((6..13).map(|p| t.piles[p].len()).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7]);
        let t = Table::deal(Kind::Spider(4), 3);
        assert_eq!(t.piles[0].len(), 50);
        assert_eq!(
            (9..19).map(|p| t.piles[p].len()).collect::<Vec<_>>(),
            [6, 6, 6, 6, 5, 5, 5, 5, 5, 5]
        );
    }

    /// Plays every game with random moves: no card is ever lost or doubled,
    /// every undo gives back exactly what was there, and saves survive.
    #[test]
    fn random_play_never_breaks_the_deck() {
        for k in KINDS {
            for seed in 0..40 {
                let mut t = Table::deal(k, seed);
                let whole = deck(&t);
                let mut rng = Rng::new(seed ^ 0x55);
                for _ in 0..150 {
                    let before = t.piles.clone();
                    let mut all = Vec::new();
                    for from in 0..t.piles.len() {
                        for at in 0..t.piles[from].len() {
                            for to in 0..t.piles.len() {
                                let m = Move { from, at, to };
                                if t.can_drop(m) {
                                    all.push(m);
                                }
                            }
                        }
                    }
                    let i = rng.below(all.len() + 1);
                    let done = if i == all.len() { t.deal_more() } else { t.play(all[i]) };
                    assert_eq!(deck(&t), whole);
                    let back = Table::load(k, &t.save()).unwrap();
                    assert_eq!(back.piles, t.piles);
                    if done && rng.below(4) == 0 {
                        assert!(t.undo());
                        assert_eq!(t.piles, before);
                    }
                }
            }
        }
    }

    /// Following the hints must always be allowed, and wins some games.
    #[test]
    fn hints_are_legal_and_can_win() {
        for k in KINDS {
            let mut wins = 0;
            for seed in 0..200 {
                let mut t = Table::deal(k, seed);
                let mut idle = 0;
                for _ in 0..600 {
                    if let Some(m) = t.finish() {
                        assert!(t.play(m));
                        continue;
                    }
                    match t.hint() {
                        Hint::Move(m) => {
                            assert!(t.play(m), "{k:?} {m:?}");
                            idle = 0;
                        }
                        Hint::Deal => {
                            assert!(t.deal_more());
                            idle += 1;
                        }
                        Hint::Nothing => break,
                    }
                    if t.won() || idle > 60 {
                        break;
                    }
                }
                wins += t.won() as u32;
            }
            println!("{k:?}: {wins} of 200 by hints alone");
            if matches!(k, Kind::Klondike(1) | Kind::Spider(1)) {
                assert!(wins > 0, "{k:?}");
            }
        }
    }

    #[test]
    fn klondike_rules() {
        let k = Kind::Klondike(1);
        let t = table(k, &[(6, &[c(0, 12)]), (7, &[c(1, 11)]), (8, &[c(2, 11)]), (9, &[c(3, 0)])]);
        let m = |from, to| t.can_drop(Move { from, at: 0, to });
        assert!(m(7, 6), "red queen on black king");
        assert!(!m(8, 6), "black queen on black king");
        assert!(m(6, 10) && !m(7, 10), "only a king fills an empty column");
        assert!(m(9, 5) && !m(9, 2) && !m(7, 3), "only an ace starts a pile");
    }

    #[test]
    fn klondike_goes_round_again_in_the_same_order() {
        let mut t = Table::deal(Kind::Klondike(3), 9);
        let first = t.piles[0].clone();
        for _ in 0..8 {
            assert!(t.deal_more());
        }
        assert!(t.piles[0].is_empty());
        t.deal_more();
        assert_eq!(t.piles[0], first);
    }

    #[test]
    fn spider_takes_a_finished_run_away() {
        let run: Vec<u8> = (1..13).rev().map(|r| c(0, r)).collect();
        let mut with = vec![5u8];
        with.extend(&run);
        let mut t = table(Kind::Spider(1), &[(9, &with), (10, &[c(0, 0)])]);
        assert!(t.play(Move { from: 10, at: 0, to: 9 }));
        assert_eq!(t.piles[1].len(), 13);
        assert_eq!(t.piles[9], [5 | UP], "the card below is turned over");
    }

    #[test]
    fn spider_moves_only_one_suit_together_and_deals_on_full_columns() {
        let mut t = table(
            Kind::Spider(2),
            &[(0, &[1; 10]), (9, &[c(0, 5), c(1, 4)]), (10, &[c(0, 5), c(0, 4)]), (11, &[c(1, 6)])],
        );
        assert!(!t.can_lift(9, 0) && t.can_lift(9, 1) && t.can_lift(10, 0));
        assert!(t.can_drop(Move { from: 10, at: 0, to: 11 }));
        assert!(!t.deal_more(), "there are empty columns");
    }

    #[test]
    fn freecell_counts_the_room() {
        let run = [c(0, 5), c(1, 4), c(0, 3), c(1, 2)];
        let mut t = table(
            Kind::FreeCell,
            &[
                (0, &[c(2, 9)]),
                (1, &[c(2, 10)]),
                (8, &run),
                (9, &[c(1, 6)]),
                (10, &[c(3, 9)]),
                (11, &[c(3, 9)]),
                (12, &[c(3, 9)]),
                (13, &[c(3, 9)]),
                (14, &[c(3, 9)]),
            ],
        );
        assert_eq!((t.room(9), t.room(15)), (6, 3));
        assert!(t.can_drop(Move { from: 8, at: 0, to: 9 }));
        assert!(!t.can_drop(Move { from: 8, at: 0, to: 15 }));
        t.piles[15] = vec![c(3, 9)];
        assert!(!t.can_drop(Move { from: 8, at: 0, to: 9 }), "four cards, room for three");
    }

    #[test]
    fn broken_saves_are_refused() {
        let k = Kind::FreeCell;
        let good = Table::deal(k, 4).save();
        for cut in 0..good.len() {
            assert!(Table::load(k, &good[..cut]).is_none());
        }
        let mut twice = good.clone();
        // Four cells, four homes and the first column's length come first.
        twice[17] = twice[18];
        assert!(Table::load(k, &twice).is_none());
        assert!(Table::load(Kind::Klondike(1), &good).is_none());
    }
}
