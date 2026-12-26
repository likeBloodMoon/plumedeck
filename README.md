# Plumedeck

Solitaire, Spider, FreeCell, Mines and Mahjong for Windows. There are no ads and no account, and it never goes online.

![The start menu with a hand of cards](docs/images/home.png)

| | |
|---|---|
| ![Solitaire](docs/images/solitaire.png) | ![Spider](docs/images/spider.png) |
| ![Mines](docs/images/mines.png) | ![Mahjong](docs/images/mahjong.png) |

## Play

Download `plumedeck.exe` from the [releases](https://github.com/likeBloodMoon/plumedeck/releases) and open it. There is nothing to install. It needs 64-bit Windows 10 or 11.

Windows may warn about an unknown publisher, because the file isn't signed. `SHA256SUMS` in the release lets you check that you have the right one.

| Game | Kinds |
|---|---|
| Solitaire | draw one or three |
| Spider | one, two or four suits |
| FreeCell | |
| Mines | 9 × 9, 16 × 16 or 30 × 16. The first square you open is always clear |
| Mahjong | two layouts, each dealt so that there is a way to clear it |

Click a card and it goes where it fits, or drag it yourself. Every kind of game keeps its own place, so you can leave Spider half way, play Mines, and come back. New game can be undone too, except in Mines.

| Key | |
|---|---|
| `1` to `5` | open a game from the start menu |
| Arrows, `Enter` | move around and play |
| `Space` | pick up cards and put them down; a flag in Mines |
| `U` or `Ctrl+Z` | undo |
| `H`, `D`, `N` | hint, deal, new game |
| `Esc` | all games |

## Small

It is one file, written in Rust with no libraries beyond Rust's own. It draws everything itself. Each build is weighed with [strawweight](https://github.com/likeBloodMoon/strawweight) on Windows, at rest and while a script plays all five games, and fails if it gets too heavy:

```
onemeg · utility class
  PASS  file         629 KB  [############........]  of 1.00 MB
  PASS  memory      1.21 MB  [##..................]  of 10.00 MB
  PASS  peak       13.23 MB  [#############.......]  of 20.00 MB
  PASS  kept         284 KB  [######..............]  of 1.00 MB
  PASS  idle CPU      0.3 %  [############........]  of 0.5 %
  PASS  freeze        44 ms  [#########...........]  of 100 ms
  PASS  startup       57 ms  [####................]  of 300 ms
under budget
```

## What it can't do yet

- Screen readers can't read the games.
- Not every Solitaire or Spider deal can be won.
- There is no sound.

## Build it

```
cargo build --release
```

`cargo test` also runs on Linux and macOS. With `PLUME_SHOTS=folder` set, it draws every screen into that folder. How it should look is in [docs/design.md](docs/design.md).

## Licence

MIT. The letters are from [Besley](assets/licences/Besley-OFL.txt), [Archivo](assets/licences/Archivo-OFL.txt) and [Noto Serif TC](assets/licences/NotoSerifTC-OFL.txt), under the SIL Open Font License. The cards, tiles and icon were drawn for this project. Plumedeck has nothing to do with Microsoft.
