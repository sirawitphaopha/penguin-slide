# Penguin Slide

[ไทย](README.md) | **English**

![version](https://img.shields.io/badge/version-0.1.3-1f7fb4)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-b7410e?logo=rust)
![three.js](https://img.shields.io/badge/three.js-0.188-black?logo=threedotjs)
![WebAssembly](https://img.shields.io/badge/WebAssembly-209%20KB-654ff0?logo=webassembly&logoColor=white)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

**[▶ Play it in your browser](https://sirawitphaopha.github.io/penguin-slide/)**

A puzzle game on ice. Pick a direction and the penguin slides until it hits a rock or the edge. Get it to the fish without falling into a hole. It plays in the browser on a computer or a phone, deals new maps for as long as you like, and gives every map an 8-character code so someone else can play the same one.

No model, picture or sound in the game was downloaded. The penguin, the fish, the rocks, the pines, the music and every sound effect are made by Rust code compiled to WebAssembly; three.js draws them.

<p align="center">
  <img src="docs/shots/01-play.png" width="820" alt="An ice board with rocks, spikes and a hole, a penguin in a red scarf, and an orange fish beside a flag"><br>
  <em>An easy map: reach the fish in five moves.</em>
</p>

## What is in it

- **Maps.** Four levels from 7×7 to 13×13. Every map can be solved, and as long as the penguin is alive it can never get stuck.
- **Things on the ice.** Rocks stop you. Spikes let you through but cost one of three hearts. Holes end the run at once.
- **Map codes** such as `01TP-2R0C`. The same code gives the same map on every computer. Lower case works, and so does typing it with the Thai keyboard layout left on.
- **Hints and undo.** Ask for the shortest way from wherever you are, and step back even after dying.
- **The penguin** waves hello while it waits, looks around, spins, shakes off the snow and looks up at you.
- **Snow** that gets heavier and lighter by itself, with wind you can hear.
- **Music and sound.** One 78-second tune that loops without a seam, and 24 sound effects.
- **A behind-the-scenes page** that shows, step by step, how a code becomes a map.
- **Two languages,** Thai and English, switchable on every page.

| | |
|---|---|
| ![A large 13 by 13 board](docs/shots/02-extreme.png) | ![The result card with 100 points](docs/shots/03-win.png) |
| Extreme, 13×13 | The shortest way scores 100 |
| ![The lab page drawing the answer on the board](docs/shots/04-lab.png) | ![Saved maps shown as postage stamps](docs/shots/05-maps.png) |
| Behind the scenes: finding the shortest way | Saved maps |

## Run it

Play at <https://sirawitphaopha.github.io/penguin-slide/> with nothing to install. To change the code or run it on your own computer, you need:

- [Node.js](https://nodejs.org) (made with version 24)
- [Rust](https://rustup.rs) with the WebAssembly target
- `wasm-bindgen` at exactly the version named in `Cargo.lock`
- [just](https://just.systems), a command runner

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install just --locked

git clone https://github.com/sirawitphaopha/penguin-slide.git
cd penguin-slide/web
npm install
cd ..
just play
```

Then open <http://127.0.0.1:3900>. Sound starts after your first click, because browsers do not allow it earlier.

## What's new

**0.1.3**

- The game can be played online at github.io.
- Dealing maps one after another gives a new one every time. The second deal used to leave two maps flipping back and forth without end.
- The music starts sooner. It used to take almost a minute.
- A mistyped map link says what is wrong with it. A stray % in the link used to crash the game.
- Hearts drop one at a time even when you press fast, and the fish's tail is attached.
- Failing to copy a code now says so, and upper and lower case count as the same map.
- The Rust tests grew from 38 to 182, and the screen checks from 204 to 300.
- The README comes in two languages, and the project has a license.

**0.1.2**

- Thai and English, with a button to switch on every page.
- A screen checker that opens the game at six screen sizes.
- The board appears sooner, and nothing overlaps while the lab page scrolls.

**0.1.0**

- First version: four levels, map codes, hints, undo, saved maps, the lab page, a penguin with idle poses, snow, music and sound.

## How to play

| To | Keyboard | Phone |
|---|---|---|
| Slide | Arrow keys or W A S D | Swipe on the board, or the direction buttons |
| Undo | Z | On-screen button |
| Restart | R | On-screen button |
| Hint | H | On-screen button |
| New map | N | On-screen button |
| Mute | M | Settings |

- **The top score is 100:** the shortest answer divided by the moves you made. Undoing does not take a move back off the count. Hearts do not change the score.
- **Save a map** with the bookmark beside its code. Saved maps are on the `#/maps` page and stay in that browser.
- **Share a map** by sending the code, or a link ending in `#/play/<code>`.

## How it works

1. A code packs the level, the way rocks are placed, how many there are and a random seed into 40 bits. The last character catches typing mistakes.
2. Rust deals boards one after another and throws away any that cannot be solved, are too easy or too long, have a dead end, or have nothing to watch out for.
3. The first four that pass compete, and the one with the most tempting wrong turns wins.
4. Models are sculpted from distance formulas and wrapped in one skin, so the penguin's head and body blend like clay.
5. Heavy work runs on separate threads, so the picture does not stutter while a map is dealt or the music is made.

## How the code is laid out

```text
penguin-slide/
├── crates/
│   ├── slide-core/                         # the game itself, in plain Rust
│   │   ├── src/
│   │   │   ├── board.rs play.rs            # the rules, and one game in play
│   │   │   ├── level.rs place.rs rng.rs    # deals maps, places rocks, picks the best
│   │   │   ├── solve.rs survey.rs          # finds the answer, compares methods
│   │   │   ├── code.rs                     # 8-character map codes
│   │   │   ├── weather.rs                  # snow and wind
│   │   │   ├── model/                      # sculpts the penguin, fish, rocks, pines
│   │   │   └── sound/                      # music and sound effects
│   │   ├── tests/                          # old codes keep their maps; page agrees
│   │   └── examples/                       # save sounds as files, time the dealer
│   └── slide-wasm/                         # bridge to the page
├── web/                                    # the page
│   ├── src/
│   │   ├── App.tsx main.tsx                # buttons, keyboard, swiping
│   │   ├── hud/                            # the play page
│   │   ├── maps/                           # saved maps
│   │   ├── lab/                            # behind the scenes
│   │   ├── scene/                          # scene, camera, penguin poses
│   │   ├── lib/                            # one game, sound, links, language
│   │   ├── text/                           # on-screen text in both languages
│   │   ├── ui/                             # shared buttons and pieces
│   │   └── styles/                         # styling
│   └── check/                              # the screen checker
├── prototype/                              # the first prototype, one HTML file
├── scripts/                                # builds the WebAssembly, watches the code
├── .github/workflows/                      # tests, builds and publishes on every push
├── docs/                                   # pictures and test reports
├── justfile                                # every command
└── CLAUDE.md                               # rules and pitfalls for whoever edits the code
```

| Part | Where | Made with |
|---|---|---|
| Rules, dealing, solving, codes | `crates/slide-core/src/` | Plain Rust, no libraries |
| 3D models | `crates/slide-core/src/model/` | Rust |
| Music and sound | `crates/slide-core/src/sound/` | Rust |
| Bridge to the web page | `crates/slide-wasm/src/` | wasm-bindgen |
| Scene, camera, penguin poses | `web/src/scene/` | three.js |
| Play, saved maps and lab pages | `web/src/hud/` `maps/` `lab/` | React and Tailwind |
| Text in both languages | `web/src/text/` | |
| Screen checker | `web/check/` | |
| The first prototype | `prototype/` | One HTML file, open it and play |

## Commands

| Command | What it does |
|---|---|
| `just play` | Build the game and open it on port 3900 |
| `just wasm` | Rebuild the WebAssembly; needed after any change in `crates/` |
| `just ui` | Rebuild the WebAssembly, check types and build the page |
| `just test` | 182 Rust tests |
| `just clippy` | Lint; a single warning fails |
| `just check` | Everything that must pass before a commit |
| `just check-ui` | Open the screen checker on port 3901 |
| `just probe` | Time how fast maps are dealt |
| `cargo run --release --example listen -- <folder>` | Save the music and sounds as files |

## Tests

- **182 Rust tests** look at the rules, how maps are dealt, that old codes still give the same maps, the shape of the models, and the sounds.
- **300 screen checks.** Run `just check-ui` and open <http://127.0.0.1:3901/check.html>. It opens the game at six screen sizes, clicks, swipes and scrolls by itself, and lists the results on the left.

**Not tried yet:** a real phone. Only phone-sized windows have been tested.

## Performance

A separate graphics card is recommended. It was made and tried on a GTX 1650. Touch screens get ice without reflections, which is lighter to draw. The music starts a little after the game opens, because it is composed on your computer.

## Built with

All open source. None of it is copied into this repository except the fonts in `prototype/`.

|  | Version | Used for | License |
|---|---|---|---|
| [Rust](https://www.rust-lang.org) | edition 2024 | Game logic, models, music, sound | MIT / Apache-2.0 |
| [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) | 0.2.130 | Connecting Rust to the page | MIT / Apache-2.0 |
| [three.js](https://threejs.org) | 0.188 | Drawing the 3D scene | MIT |
| [React Three Fiber](https://github.com/pmndrs/react-three-fiber) and [drei](https://github.com/pmndrs/drei) | 9.8 and 10.7 | Using three.js from React | MIT |
| [React](https://react.dev) | 19.3 | Pages and buttons | MIT |
| [Tailwind CSS](https://tailwindcss.com) | 4.3 | Styling | MIT |
| [Lucide](https://lucide.dev) | 1.96 | Icons | ISC |
| [Vite](https://vite.dev) | 8.4 | Building the page | MIT |
| [TypeScript](https://www.typescriptlang.org) | 7.1 | Type checking | Apache-2.0 |
| [Pattaya](https://fonts.google.com/specimen/Pattaya), [Sarabun](https://fonts.google.com/specimen/Sarabun), [Roboto Mono](https://fonts.google.com/specimen/Roboto+Mono) | 5.3 (Fontsource) | Fonts | OFL-1.1 |

## Contact

Questions, bug reports and ideas are welcome: open an issue on [GitHub](https://github.com/sirawitphaopha/penguin-slide/issues), or write to

- siravitphoapha9928@gmail.com
- siravitphoapha9928@hotmail.com

If a map looks wrong, send its code and the same map can be opened straight away.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

The fonts in `prototype/` are not part of this: they stay under OFL-1.1 from their makers.
