# The interface

It belongs to the same world as the figures and the title painting: cast by the same smith,
lit by the same fires. Nothing on it may remind of a web page or of a tool.

## Material and light

- **Bronze, black glass, soot.** Every border is cast bronze, dark in its recesses, bright and a
  little golden where hands touch it. Behind it lies glass, nearly black, that lets the world
  shimmer through. The pieces are modelled once (`tools/ui/forge.py`) and lit warm from the upper
  left with a blue rim from the upper right, like every figure.
- **Colours** (`src/ui/look.rs`): bone for text, gold for names of places, pages and people, ember
  only where something lives or wants attention, teal for souls and for what heals the land, blue
  for cold and for a resource that is missing. Rarities have one colour each, everywhere.
- **Icons.** Skills are paintings, cut to one size and laid into the same bronze ring by
  `ui_icon.wgsl`. Things are the pieces of the kit themselves, rendered in Blender: what lies on
  the ground looks the same in the bag. Everything else is a carved sign, tinted by the game.
  No emoji, no letters in place of an icon.

## Letters

Three files, each with the Latin and the Chinese letters of one use: `text` (Crimson Pro and Noto
Serif SC), `strong` (the same, heavy), `title` (Cinzel and Noto Serif SC, heavy). Figures have
equal width. They hold exactly what the game writes, `text` the common characters besides; a test
reads every text of the game and names what is missing, `tools/ui/fonts.py` makes them again.

- Never under 14 pixels in a window of 1080 lines, never under 11 on a phone.
- Letters over the world carry a soft dark halo (`Ink::lit`), several lines of them a dark breath
  without edges as well (`haze`). Letters on glass need neither.
- One language at a time. Chinese is the default. Every text is an `L(chinese, english)` beside
  the thing it belongs to.

## Movement

Everything comes and goes within 120 to 220 milliseconds (`src/ui/motion.rs`). Every change is
seen: a bar loses at once and a pale ghost follows, a slot that becomes ready flashes once, a
refused key shakes its slot and says why. Nothing blinks without a reason.

## Sizes

`Form` (`src/ui/look.rs`) is the one place that knows the window. It says how large a point is,
whether fingers play, and whether the window stands upright; everything asks it and nothing asks
the window itself. On a phone the middle of the picture stays free, whatever can be touched is at
least 44 points large, and a touch only shows a thing: wearing, selling and throwing away are
buttons of their own. A finger that rests shows what a mouse shows by hovering.

## Rules for new parts

- Whatever can be pressed carries an `Act` and explains itself with a `Tip` or with words on it.
- A width told to a button, a tab or a choice is the least it has: it grows with its words, and
  its ends keep their shape. No label lies on the bronze around it.
- A list (`list` in `src/ui/page/mod.rs`) may be longer than its place: it fades where it goes
  on, with a small arrow.
- An open page is drawn from what the rules say and follows it. What a page is newly drawn from
  has to wake it (`Open`, `Drawn` in `src/ui/page/mod.rs`).
- A new way to do something belongs into `src/ui/keys.rs`: the page of the options lists it from
  there. If nobody finds it alone, it becomes a `Lesson`, told by `src/ui/hud/hint.rs` until it
  has been done once.
- The interface reads the rules and asks them for something with a `Wish`. It never changes them.
- Numbers that move live in a `Feed`, not in a material of their own: one material draws all
  frames, one all icons.
- Pages are put together from `src/ui/parts.rs`. A new kind of button belongs there.
- Glass lets the world through, but what lies over other words is solid: tooltips and questions.
- Pictures the title shows lie in `assets/images/ui/`, all others in `assets/images/pages/`: on
  the web only the first folder is waited for before the title stands.
- A new land needs a chart (`tools/ui/chart.py`, a line in `assets/data/ui_charts.ron`) and names
  for its parts (`name_of_part` in `src/ui/hud/map.rs`). A new text may need new letters
  (`tools/ui/fonts.py`). Tests say what is missing.

## Files

| Where | What |
| --- | --- |
| `src/ui/hud/` | what is seen while playing: bar, map, bosses, world, speech, stick |
| `src/ui/page/` | the pages over the world that stands still |
| `src/ui/title.rs` | loading, title, choice of a hero |
| `src/ui/tip.rs` | what everything says about itself |
| `src/ui/keys.rs`, `src/ui/hud/hint.rs` | what is pressed for what, and the first lessons |
| `src/ui/paint.rs`, `assets/shaders/ui_*.wgsl` | how it is drawn |
| `tools/ui/` | how the pictures and letters are made; each program says how to call it |

## Looking at it

The capture program plays without a window and takes pictures (`src/harness/`). `press` finds a
button by its words, `over` rests the pointer on one, `page` opens a page, `bag` fills the bag,
`lang` changes the language, `door title` and `door chapter` stay on the loading page:

```sh
cargo run --release --features harness --bin capture -- out --size 1600x900 \
  -e 'play; hero Warden 12; bag 23; wait 1; page hero; wait 0.5; shot hero'
BEVY_OPEN_ARPG_TOUCH=1 cargo run --release --features harness --bin capture -- out --size 844x390 \
  -e 'play; wait 1; shot phone'
```

`cargo test ui::` lays out every page in five windows and both languages and complains about
what leaves the window or its frame, lies on something else, is too small to read, does not explain
itself or stays as it was when what it shows has changed.
