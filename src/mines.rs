//! Mines: open every square that holds none.

use crate::rng::Rng;

const MINE: u8 = 1;
const OPEN: u8 = 2;
const FLAG: u8 = 4;

#[derive(Clone)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub mines: usize,
    seed: u32,
    /// Mines are laid after the first square is opened, never next to it.
    laid: bool,
    cells: Vec<u8>,
    /// The mine that was stepped on.
    pub hit: Option<usize>,
}

pub const SIZES: [(usize, usize, usize); 3] = [(9, 9, 10), (16, 16, 40), (30, 16, 99)];

impl Field {
    pub fn new(size: usize, seed: u32) -> Self {
        let (w, h, mines) = SIZES[size];
        Self {
            w,
            h,
            mines,
            seed,
            laid: false,
            cells: vec![0; w * h],
            hit: None,
        }
    }
    pub fn near(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (w, h) = (self.w as i32, self.h as i32);
        let (x, y) = (i as i32 % w, i as i32 / w);
        (-1..=1)
            .flat_map(move |dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(move |(a, b)| (*a, *b) != (x, y) && *a >= 0 && *b >= 0 && *a < w && *b < h)
            .map(move |(a, b)| (b * w + a) as usize)
    }
    fn lay(&mut self, first: usize) {
        let mut free: Vec<usize> = (0..self.cells.len())
            .filter(|i| *i != first && !self.near(first).any(|n| n == *i))
            .collect();
        Rng::new(self.seed).shuffle(&mut free);
        for i in &free[..self.mines] {
            self.cells[*i] |= MINE;
        }
        self.laid = true;
    }
    pub fn mine(&self, i: usize) -> bool {
        self.cells[i] & MINE != 0
    }
    pub fn open(&self, i: usize) -> bool {
        self.cells[i] & OPEN != 0
    }
    pub fn flag(&self, i: usize) -> bool {
        self.cells[i] & FLAG != 0
    }
    pub fn count(&self, i: usize) -> usize {
        self.near(i).filter(|n| self.mine(*n)).count()
    }
    pub fn started(&self) -> bool {
        self.laid
    }
    pub fn left(&self) -> i32 {
        self.mines as i32 - self.cells.iter().filter(|c| *c & FLAG != 0).count() as i32
    }
    pub fn won(&self) -> bool {
        self.laid && self.hit.is_none() && self.cells.iter().all(|c| c & (MINE | OPEN) != 0)
    }
    pub fn over(&self) -> bool {
        self.hit.is_some() || self.won()
    }
    pub fn mark(&mut self, i: usize) -> bool {
        let ok = !self.over() && !self.open(i);
        if ok {
            self.cells[i] ^= FLAG;
        }
        ok
    }
    /// Opens a square, and all around it when no mine is near. On an open
    /// number whose flags are all set, opens the rest around it.
    pub fn step(&mut self, i: usize) -> bool {
        if self.over() || self.flag(i) {
            return false;
        }
        if self.open(i) {
            let flags = self.near(i).filter(|n| self.flag(*n)).count();
            if flags == 0 || flags != self.count(i) {
                return false;
            }
            let rest: Vec<usize> = self.near(i).filter(|n| !self.open(*n) && !self.flag(*n)).collect();
            let any = !rest.is_empty();
            for n in rest {
                self.reveal(n);
            }
            return any;
        }
        if !self.laid {
            self.lay(i);
        }
        self.reveal(i);
        true
    }
    fn reveal(&mut self, i: usize) {
        if self.mine(i) {
            self.cells[i] |= OPEN;
            self.hit = Some(i);
            return;
        }
        let mut todo = vec![i];
        while let Some(i) = todo.pop() {
            if self.open(i) || self.flag(i) {
                continue;
            }
            self.cells[i] |= OPEN;
            if self.count(i) == 0 {
                todo.extend(self.near(i));
            }
        }
    }
    pub fn save(&self) -> Vec<u8> {
        let mut out = self.seed.to_le_bytes().to_vec();
        out.push(self.laid as u8);
        out.extend(&self.cells);
        out
    }
    pub fn load(size: usize, b: &[u8]) -> Option<Self> {
        let mut f = Self::new(size, u32::from_le_bytes(b.get(..4)?.try_into().ok()?));
        f.laid = *b.get(4)? != 0;
        f.cells = b[5..].to_vec();
        let mines = f.cells.iter().filter(|c| *c & MINE != 0).count();
        let whole = f.cells.len() == f.w * f.h && mines == if f.laid { f.mines } else { 0 };
        let safe = !f.cells.iter().any(|c| c & (MINE | OPEN) == MINE | OPEN || c & !7 != 0);
        (whole && safe).then_some(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_square_is_always_clear() {
        for size in 0..3 {
            for seed in 0..60 {
                let mut f = Field::new(size, seed);
                let i = Rng::new(seed).below(f.w * f.h);
                assert!(f.step(i));
                assert!(f.hit.is_none() && f.count(i) == 0);
                assert_eq!((0..f.w * f.h).filter(|i| f.mine(*i)).count(), f.mines);
            }
        }
    }

    #[test]
    fn opening_all_but_the_mines_wins() {
        let mut f = Field::new(1, 5);
        f.step(0);
        for i in 0..f.w * f.h {
            if !f.mine(i) && !f.open(i) {
                assert!(!f.won());
                f.step(i);
            }
        }
        assert!(f.won() && f.over());
    }

    #[test]
    fn flags_guard_and_numbers_open_the_rest() {
        let mut f = Field::new(0, 3);
        f.step(40);
        let mine = (0..81).find(|i| f.mine(*i)).unwrap();
        f.mark(mine);
        assert!(!f.step(mine) && f.hit.is_none(), "a flag can't be stepped on");
        f.mark(mine);
        let n = (0..81)
            .find(|i| f.open(*i) && f.count(*i) > 0 && f.near(*i).any(|k| !f.open(k) && !f.mine(k)))
            .unwrap();
        assert!(!f.step(n), "nothing happens before the flags are set");
        for k in f.near(n).filter(|k| f.mine(*k)).collect::<Vec<_>>() {
            f.mark(k);
        }
        assert!(f.step(n) && f.hit.is_none());
        assert!(f.near(n).all(|k| f.open(k) || f.flag(k)));
    }

    #[test]
    fn saves_come_back_and_broken_ones_do_not() {
        let mut f = Field::new(2, 8);
        assert!(Field::load(2, &f.save()).is_some());
        f.step(77);
        let b = f.save();
        assert_eq!(Field::load(2, &b).unwrap().cells, f.cells);
        assert!(Field::load(1, &b).is_none());
        for cut in 0..b.len() {
            assert!(Field::load(2, &b[..cut]).is_none());
        }
    }
}
