# Design

[Back to the README](../README.md)

How Plumedeck should look, and why. Every colour, size and time on the screens is a name in [`src/theme.rs`](../src/theme.rs); pictures live in [`src/art.rs`](../src/art.rs). To change the look, change it there and here first.

## The idea

You sit at a card table. What you see is cloth, cards and paper, and one bar with the tools.

## Material

| Material | Where | Rules |
|---|---|---|
| Cloth | the whole window | One flat colour with a weave you only notice up close. Green, blue or red |
| Bar | top, 48 high | The cloth's darker shade. Title bar and tools in one, so the game gets the height |
| Card stock | cards, tiles, closed squares | Nearly white, `#FCFBF7`. The brightest thing on the screen |
| Paper | results and notes | Card stock with ink on it. Corners of 6 |

Only things that lie on the cloth throw a shadow. There are no gradients, glows or see-through panels.

## Colour

| Name | Value | Used for |
|---|---|---|
| `TEXT`, `TEXT2` | `#FFFFFF`, `#DDE4DD` | words on cloth and bar |
| `ON_PAPER`, `ON_PAPER2` | `#1C1F26`, `#5B5E66` | words on paper |
| `MARK` | `#FFD34E` | the chosen option, keyboard focus, a hint. Nothing else is yellow on the screens |
| `RED`, `INK` | `#C82F2B`, `#1C1F26` | the suits |

A test holds text to a contrast of 4.5 to 1 on all three cloths and their bars, and the mark to 3 to 1.

## Type

Besley for names and card numbers. It is a Clarendon, the kind of letter that has been on playing cards and game boxes since the 1800s. Archivo for everything you press or read. Sizes: 54, 30, 25 and 17 for Besley, 16 and 14.5 for Archivo.

## Space

Distances are 8, 12, 16, 24 or 32.

## Motion

Things start quickly and land gently, and nothing moves unless you moved it. The exception is the feathers after a win, which stop after four seconds. With animations off in Windows, everything happens at once.

| What | Time |
|---|---|
| A card lifts, a button lights up | 110 ms |
| A card goes to its place, higher in the middle of its way | 190 ms, a little more when it is far |
| A card turns over | as long as it travels |
| A square of Mines opens, in rings from where you clicked | 190 ms each |
| Two matching tiles meet and leave | 360 ms |
| The start menu changes its picture, and the feather glides to the name | 300 ms |
| The result comes in | 380 ms |

Moving and dragging cards takes about a millisecond per picture, so it keeps up with a 165 Hz screen. A whole deal in a very large window takes up to twice the time such a screen allows. `PLUME_BENCH=1 cargo test --release bench -- --nocapture` measures it, and `PLUME_FILM=folder cargo test film` writes the animations as pictures.

## Pictures

All of it is drawn for these games, in code.

- Jack, Queen and King are a fox, an owl and a stag. The coat shows the suit: blue for spades, red for hearts, green for clubs, orange for diamonds.
- The feather is the sign of the games. It is on the aces and the card backs, it is the flag in Mines, and it is the one of bamboo in Mahjong.
- A mine is a red moon.

## Words

Short, and what a person at the table would say. Name what happened and what to do next: "No free pairs left. Shuffle, or undo a few." No exclamation marks, no praise.
