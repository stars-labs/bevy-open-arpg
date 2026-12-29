# Repository Guidelines

Guidance for coding agents and people who work on this repository: an original dark-fantasy action RPG seen from above, one Rust 2024 crate on Bevy 0.19, for the desktop and for browsers with WebGPU.

## Commands

```bash
cargo run                                                    # play
cargo run --features dev_tools                               # debug tools, file watching, free camera
cargo run --locked -- --headless-smoke --smoke-chapter=2 --smoke-frames=120   # rules only, no window

cargo fmt --all -- --check
cargo check --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --all-features --locked

cargo check --locked --target wasm32-unknown-unknown --no-default-features --features webgpu
bash scripts/build_web.sh                                    # the whole web bundle in web/
```

All of them must pass before a change is done. The Nix flake (`.envrc` with direnv) brings the toolchain, Blender and the native libraries.

## Look at what you changed

The `capture` program plays the real game offscreen under a script and writes frames. Judge every visible change by its pictures, and motion by a row of them.

```bash
cargo run --features harness --bin capture -- out/look --size 1600x900 \
  -e 'hero Warden 8; play 1; tp -5 26; foe skeleton 3 -2; wait 1; shot a; key KeyR; rec blow 1.2 4'
```

`src/harness/script.rs` lists the commands: `hero`, `play`, `story`, `tp`, `foe`, `key`, `aim`, `touch`, `shot`, `rec`, `bench` and more. The clock runs in fixed steps, so the same script gives the same frames.

## Layout

| Path | What it owns |
| --- | --- |
| `src/app.rs`, `options.rs`, `settings.rs` | putting the program together, its command line, the player's settings |
| `src/chapter.rs`, `quest/` | the two chapters: steps, folk, words, things that open |
| `src/world/` | map, wilderness, roads, ground, kit, fires, moods, camera |
| `src/hero/` | classes, skills, growth, talents, spirits |
| `src/foe/`, `src/combat/` | enemies and how they decide; attacks, shapes, blows, shots |
| `src/loot/`, `src/record.rs` | things, drops, the trader; the save file |
| `src/actor/` | figures: skeleton, moves, cloaks |
| `src/fx/`, `src/sound/` | what a blow looks and sounds like |
| `src/ui/` | every page and the display in play |
| `src/arena.rs`, `*/trials.rs` | the rules without a picture, for tests and balance runs |
| `assets/data/*.ron` | all numbers and words |
| `tools/` | the programs that make every asset |

## How the parts work together

- **Rules and picture are apart.** The rules run without a window (`WorldPlugin`, `CombatPlugin`, …); the picture is added by the `…RenderPlugin`s and never changes the rules.
- **One truth for a move.** `actor::Act` says what a body does and since when. Figure, effects and sounds are read from it, so a blow is seen at the moment and in the `Shape` in which the rules hit.
- **What is drawn blocks.** The map file (`assets/maps/`) carries height, ground, walls and water for both sides; tests walk the ways of the story and the roads.
- **Pages only wish.** The interface writes `Wish`; the game answers with `Granted` or `Refused`.
- **Numbers are data.** Balance, words, moods and loot live in `assets/data/*.ron`, are read once and are `'static` from then on. Every text has both languages; a page never mixes them.
- `GameState` is `Loading`, `Menu` or `Playing`; `Page` is what lies over the game and pauses it.

## Rules of the house

- Put a test beside every rule you change, named after what it promises. Test behaviour, not wiring.
- Keep the crate compiling for `wasm32-unknown-unknown`. Native-only Bevy features belong to `native`, tools to `dev_tools`, `harness` is never shipped. The feature list in `Cargo.toml` is explicit; say why when you change it.
- WebGPU allows 16 samplers in a shader stage and no 16-bit PNG. Take derivatives before you branch: browsers refuse them in non-uniform control flow.
- Files of the rules are embedded for the web by `built_in!` in `src/data.rs`; a test demands every one of them.
- Assets are made by the programs in `tools/`. Change the program, run it, commit both. [docs/ASSET_SOURCES.md](docs/ASSET_SOURCES.md) says which program writes which folder and what it starts from; keep it true.
- Original designs only. No assets, names or logos of other games.
- Commits are small and carry Conventional Commit subjects (`feat:`, `fix:`, `docs:`). Update `CHANGELOG.md` for what players notice and the documents for what you make untrue.
