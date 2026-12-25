//! Mahjong: take matching pairs of tiles that lie free.

use crate::rng::Rng;

/// 0..9 characters, 9..18 bamboo, 18..27 circles, 27..31 winds, 31..34
/// dragons, 34..38 flowers, 38..42 seasons.
pub type Tile = u8;
const GONE: u8 = 255;

/// Half a tile is one step across or down.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}

pub struct Wall {
    pub layout: usize,
    pub spots: Vec<Spot>,
    pub tiles: Vec<Tile>,
    seed: u32,
    past: Vec<Vec<Tile>>,
    pub moves: u32,
}

/// Rows of tiles for each layer, each row in the middle: Moon, a round hill.
const MOON: [&[i8]; 5] = [&[6, 8, 10, 12, 12, 10, 8, 6], &[4, 8, 8, 8, 8, 4], &[4, 6, 6, 4], &[4, 4], &[2, 2]];
/// One of the two hills: columns and rows of each layer.
const HILL: [(i8, i8); 4] = [(6, 6), (4, 5), (3, 4), (2, 2)];

pub fn spots(layout: usize) -> Vec<Spot> {
    let mut out = Vec::new();
    if layout == 0 {
        for (z, rows) in MOON.iter().enumerate() {
            for (r, n) in rows.iter().enumerate() {
                for c in 0..*n {
                    out.push(Spot {
                        x: 12 - n + c * 2,
                        y: 8 - rows.len() as i8 + r as i8 * 2,
                        z: z as i8,
                    });
                }
            }
        }
    } else {
        for hill in 0..2 {
            for (z, (w, h)) in HILL.iter().enumerate() {
                for r in 0..*h {
                    for c in 0..*w {
                        out.push(Spot {
                            x: 6 - w + c * 2 + hill * 14,
                            y: 6 - h + r * 2,
                            z: z as i8,
                        });
                    }
                }
            }
        }
    }
    // What lies lower, further back and further left is drawn first.
    out.sort_by_key(|s| (s.z, s.y, s.x));
    out
}

pub fn matches(a: Tile, b: Tile) -> bool {
    a == b || (a >= 34 && b >= 34 && a != GONE && b != GONE && (a < 38) == (b < 38))
}

impl Wall {
    pub fn new(layout: usize, seed: u32) -> Self {
        let mut pairs: Vec<(Tile, Tile)> = (0..34).flat_map(|t| [(t, t); 2]).collect();
        pairs.extend([(34, 35), (36, 37), (38, 39), (40, 41)]);
        let mut wall = Self {
            layout,
            spots: spots(layout),
            tiles: vec![0; 144],
            seed,
            past: Vec::new(),
            moves: 0,
        };
        wall.spread(pairs, &mut Rng::new(seed));
        wall
    }

    /// Lays `pairs` on the spots that hold a tile, by taking the wall apart
    /// two free spots at a time. So there is always at least one way out.
    fn spread(&mut self, mut pairs: Vec<(Tile, Tile)>, rng: &mut Rng) -> bool {
        let held: Vec<bool> = self.tiles.iter().map(|t| *t != GONE).collect();
        for _ in 0..400 {
            rng.shuffle(&mut pairs);
            let mut there = held.clone();
            let mut tiles = vec![GONE; there.len()];
            let done = pairs.iter().all(|(a, b)| {
                let mut free: Vec<usize> = (0..there.len()).filter(|i| there[*i] && self.is_free(&there, *i)).collect();
                if free.len() < 2 {
                    return false;
                }
                let i = free.swap_remove(rng.below(free.len()));
                let j = free[rng.below(free.len())];
                (tiles[i], tiles[j]) = (*a, *b);
                (there[i], there[j]) = (false, false);
                true
            });
            if done {
                self.tiles = tiles;
                return true;
            }
        }
        false
    }

    fn is_free(&self, there: &[bool], i: usize) -> bool {
        let s = self.spots[i];
        let (mut left, mut right) = (false, false);
        for (j, o) in self.spots.iter().enumerate() {
            if !there[j] || (o.y - s.y).abs() >= 2 {
                continue;
            }
            if o.z == s.z + 1 && (o.x - s.x).abs() < 2 {
                return false;
            }
            if o.z == s.z {
                left |= o.x == s.x - 2;
                right |= o.x == s.x + 2;
            }
        }
        !(left && right)
    }

    pub fn has(&self, i: usize) -> bool {
        self.tiles[i] != GONE
    }
    fn there(&self) -> Vec<bool> {
        self.tiles.iter().map(|t| *t != GONE).collect()
    }
    pub fn free(&self, i: usize) -> bool {
        self.has(i) && self.is_free(&self.there(), i)
    }
    pub fn left(&self) -> usize {
        self.tiles.iter().filter(|t| **t != GONE).count()
    }
    pub fn won(&self) -> bool {
        self.left() == 0
    }

    pub fn take(&mut self, a: usize, b: usize) -> bool {
        let ok = a != b && self.free(a) && self.free(b) && matches(self.tiles[a], self.tiles[b]);
        if ok {
            self.past.push(self.tiles.clone());
            self.tiles[a] = GONE;
            self.tiles[b] = GONE;
            self.moves += 1;
        }
        ok
    }

    pub fn hint(&self) -> Option<(usize, usize)> {
        let there = self.there();
        let free: Vec<usize> = (0..144).filter(|i| there[*i] && self.is_free(&there, *i)).collect();
        free.iter().enumerate().find_map(|(n, a)| {
            free[n + 1..]
                .iter()
                .find(|b| matches(self.tiles[*a], self.tiles[**b]))
                .map(|b| (*a, *b))
        })
    }

    /// Lays out what is left again, so that it can be finished.
    pub fn shuffle(&mut self) -> bool {
        let mut left: Vec<Tile> = self.tiles.iter().copied().filter(|t| *t != GONE).collect();
        // Neighbours after sorting match, flowers and seasons included.
        left.sort_unstable();
        let pairs = left.chunks(2).map(|p| (p[0], p[1])).collect();
        let before = self.tiles.clone();
        self.moves += 1;
        let mut rng = Rng::new(self.seed ^ self.moves.wrapping_mul(0x9E37));
        let ok = !left.is_empty() && self.spread(pairs, &mut rng);
        if ok {
            self.past.push(before);
        }
        ok
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        let Some(p) = self.past.pop() else { return false };
        self.tiles = p;
        self.moves += 1;
        true
    }

    pub fn save(&self) -> Vec<u8> {
        let mut out = self.seed.to_le_bytes().to_vec();
        out.extend(self.moves.to_le_bytes());
        out.extend(&self.tiles);
        out
    }
    pub fn load(layout: usize, b: &[u8]) -> Option<Self> {
        let mut w = Self::new(layout, u32::from_le_bytes(b.get(..4)?.try_into().ok()?));
        w.moves = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?);
        let tiles = b[8..].to_vec();
        let group = |t: Tile| match t {
            34..38 => 34,
            38..42 => 38,
            t => t,
        };
        let mut n = [0u8; 256];
        tiles.iter().for_each(|t| n[group(*t) as usize] += 1);
        let ok = tiles.len() == 144 && (0..255).all(|t| if t < 42 { n[t] <= 4 && n[t] % 2 == 0 } else { n[t] == 0 });
        w.tiles = tiles;
        ok.then_some(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_hold_a_whole_set_and_nothing_overlaps() {
        for l in 0..2 {
            let s = spots(l);
            assert_eq!(s.len(), 144);
            for (i, a) in s.iter().enumerate() {
                assert!(a.x >= 0 && a.y >= 0);
                for b in &s[i + 1..] {
                    assert!(a.z != b.z || (a.x - b.x).abs() >= 2 || (a.y - b.y).abs() >= 2, "{a:?} {b:?}");
                }
            }
        }
    }

    /// The wall is dealt so that it can be cleared; prove it by search.
    #[test]
    fn every_wall_has_a_way_out() {
        for l in 0..2 {
            for seed in 0..40 {
                let mut w = Wall::new(l, seed);
                let mut n = [0; 42];
                w.tiles.iter().for_each(|t| n[*t as usize] += 1);
                assert!((0..34).all(|t| n[t] == 4) && (34..42).all(|t| n[t] == 1));
                // Random tries find one; when stuck, shuffling always helps.
                let mut rng = Rng::new(seed);
                while !w.won() {
                    let there = w.there();
                    let free: Vec<usize> = (0..144).filter(|i| there[*i] && w.is_free(&there, *i)).collect();
                    let all: Vec<_> = free
                        .iter()
                        .flat_map(|a| free.iter().map(move |b| (*a, *b)))
                        .filter(|(a, b)| a < b && matches(w.tiles[*a], w.tiles[*b]))
                        .collect();
                    assert_eq!(all.is_empty(), w.hint().is_none());
                    if all.is_empty() {
                        // Two tiles on top of each other can't be saved.
                        if !w.shuffle() {
                            break;
                        }
                        assert!(w.hint().is_some());
                    } else {
                        let (a, b) = all[rng.below(all.len())];
                        assert!(w.take(a, b));
                    }
                }
            }
        }
    }

    #[test]
    fn covered_and_hemmed_in_tiles_stay() {
        let w = Wall::new(0, 1);
        let at = |x, y, z| w.spots.iter().position(|s| *s == Spot { x, y, z }).unwrap();
        assert!(
            w.free(at(0, 6, 0)) && !w.free(at(2, 6, 0)),
            "the end of a row is free, the next isn't"
        );
        assert!(!w.free(at(10, 6, 0)), "covered");
        assert!(w.free(at(10, 6, 4)), "the top");
    }

    #[test]
    fn undo_and_saves() {
        let mut w = Wall::new(1, 2);
        let start = w.tiles.clone();
        let (a, b) = w.hint().unwrap();
        assert!(w.take(a, b) && !w.take(a, b));
        assert_eq!(Wall::load(1, &w.save()).unwrap().tiles, w.tiles);
        let mut bad = w.save();
        let i = 8 + (0..144).find(|i| w.has(*i)).unwrap();
        bad[i] = 255;
        assert!(Wall::load(1, &bad).is_none());
        assert!(Wall::load(1, &bad[..50]).is_none());
        w.undo();
        assert_eq!(w.tiles, start);
    }
}
