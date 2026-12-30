# Bevy Open ARPG

[![Build](https://github.com/stars-labs/bevy-open-arpg/actions/workflows/ci.yml/badge.svg)](https://github.com/stars-labs/bevy-open-arpg/actions/workflows/ci.yml)
[![Release](https://github.com/stars-labs/bevy-open-arpg/actions/workflows/deploy-wasm-pages.yml/badge.svg)](https://github.com/stars-labs/bevy-open-arpg/actions/workflows/deploy-wasm-pages.yml)
[![GitHub release](https://img.shields.io/github/v/release/stars-labs/bevy-open-arpg)](https://github.com/stars-labs/bevy-open-arpg/releases/latest)
[![GitHub Pages](https://img.shields.io/badge/pages-live-brightgreen)](https://stars-labs.github.io/bevy-open-arpg/)

An original dark-fantasy action RPG made with [Bevy](https://bevyengine.org), for the desktop
and for browsers with WebGPU. In Simplified Chinese and in English.

## The game

An abbey burned for a hundred nights, and what sleeps under it does not stay dead. The story
has two chapters:

- **The Ashen Reliquary** – through the camp, the ossuary field and the chapel to Malrec, the
  Keeper of Ash.
- **The Hollow Bastion** – past Vesper, the Bell Warden, to Nyxara, the Hollow Matron.

Every place of the story is made by hand. Around it lies a wilderness that is made up as you
walk, always the same for the same chapter: ruins, graves and chapels, each with those who
haunt it, some with a chest.

Four heroes, each with seven skills, two runes for every skill, talents and a way to fight:

| Hero | Fights with | Lives on |
| --- | --- | --- |
| Ashbound Warden | greatsword, in the thick of it | Fury |
| Boneshot Stalker | bow and leaps, from afar | Malice |
| Embercaller | staff, fire and frost | Arcana |
| Soulbinder | the dead that obey | Soul Energy |

What the rules are and which numbers they aim at is in [the design](docs/GAME_DESIGN.md).

## Play

In the browser: <https://stars-labs.github.io/bevy-open-arpg/> (Chrome or Edge). The pack of
the chapters is fetched once, behind the title, and then kept for offline play.

On the desktop, with a current stable Rust:

```bash
cargo run --release
```

Bevy lists the [packages Linux needs](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md);
with Nix, `nix develop` brings them all.

| | Keyboard and mouse | Gamepad | Phone and tablet |
| --- | --- | --- | --- |
| Walk | WASD, or hold the left button on the ground | left stick | left thumb, anywhere |
| Strike | left button on an enemy; right button on the spot | X | the large button |
| Skills | Q, E, R, and C for the ultimate | Y, right shoulder and trigger; left trigger | the arc around it |
| Dodge | Shift | B | its button |
| Drink | F | left shoulder | its button |
| Use, talk, read | Space | A | the button that appears |
| Zoom | wheel | – | two fingers |
| Way home | T | – | on the map |
| Hero, skills, journal and map | I, K, J, M | – | signs at the upper edge |
| Pause, close | Escape | – | sign at the upper edge |
| Choose in the title | arrow keys and Enter, or the mouse | – | a tap |

The game tells the first steps itself, each until it has been done once. Rest the pointer on
anything, or hold a finger on it, and it explains itself. Language, loudness, quality, shaking,
damage numbers and this list of keys are in the options, reached from the title and from the pause.

Options of the command line:

| Option | Effect |
| --- | --- |
| `--mute` | no sound |
| `--render-profile=compat\|webgl2\|gl` | for old graphics cards |
| `--x11`, `--wayland` | which window system to use |
| `--headless-smoke --smoke-chapter=2 --smoke-frames=120` | plays a chapter without graphics and ends |

Books of the heroes and the settings lie in `~/.local/share/bevy-open-arpg`, on the web in the
browser's own storage. The game keeps one hero of every class and writes down by itself.

## Work on it

[AGENTS.md](AGENTS.md) explains how the program is built and what a change has to pass,
[CONTRIBUTING.md](CONTRIBUTING.md) how to hand it in. In short:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Numbers and texts are in `assets/data/*.ron`; the program reads them when it starts, so most of
the balance can be changed without compiling. All other assets are written by the programs in
`tools/`; [where the assets come from](docs/ASSET_SOURCES.md) lists them with their licences.

`cargo run --features harness --bin capture` plays a script without a window and saves pictures
of it. `src/harness/script.rs` lists the commands.

## Web build and releases

```bash
bash scripts/build_web.sh      # wasm, JavaScript and assets into web/
python3 -m http.server -d web  # then open http://localhost:8000
```

Browsers lack some of what the desktop has: soft shadows, ambient occlusion and contact shadows
are left out there.

Every push to `main` builds the web version, publishes it as the rolling `web-latest` release
and puts exactly these files on GitHub Pages. Tags `v*` also build the desktop versions.
[docs/releasing.md](docs/releasing.md) has the details; `scripts/release_github.sh` does it from
the command line.

## Licence

[MIT](LICENSE). Pictures, models and sounds from others are CC0 or CC BY; their authors are
named in [the list of assets](docs/ASSET_SOURCES.md) and on the credits page of the game.
