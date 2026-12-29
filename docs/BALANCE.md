# Balance

How the game is meant to feel in numbers, how that is measured, and what was measured last.
Nobody turns a number of `assets/data/` by feeling: measure, change the smallest cause, measure again.

## The curve

Three people are looked at. The *new* one answers after 0.45 s, gets out of the way of a third of what
is announced, stands still while striking and uses skills when they come to mind. The *practised* one
answers after 0.30 s, evades two thirds, keeps moving and uses skills on groups. The *good* one answers
after 0.20 s, evades nearly everything and saves the great skill. All of them follow some of the old roads
into the wilderness, stop for a breath after a fight and pick up what lies there; none of them reads, and
the clock stands still on every page.

| What | Curve (practised, if nobody else is named) |
| --- | --- |
| Chapter I | 12-16 minutes on the clock |
| Both chapters | 20-40 minutes |
| A plain enemy of the hero's level | 2-4 plain strikes at every level |
| A pack | 6-14 s |
| The one that stands out | a champion 6-10 s, an elite 10-16 s from the first wound to the last |
| Bosses | Vhal 45-70 s, Malrec 75-110 s, the last one 90-150 s |
| A plain enemy's blow | 4-9 % of the life |
| A boss's blow | 18-35 % of the life; nothing kills from full life at once |
| Standing still in a pack | death after 5-9 s |
| Falls in chapter I | new 1-4 and still comes through, practised 0-1, good none, but packs hit back |
| Falls in both chapters | practised 0-3 |
| Flasks | the new one drinks 1-3 in a hard fight; 40-70 % of all are used between two rests |
| Longest stretch without a blow on either side | below 20 s |
| Rhythm | camp < road < crossing < seals < nave < Malrec, with a breath after every peak; chapter II begins below Malrec |
| Levels | 10-12 at Malrec, about 20 at the end; one every 60-90 s at first, later every 2-3 minutes |
| Something better to wear | every 2-3 minutes |
| First rare thing, first legend | within 5 minutes; in 70 % of the runs before the end of chapter I |
| The merchant | two or three decisions a visit |
| Classes | within ±20 % in time and ±1 fall of each other |
| Every skill, rune, talent and virtue | 3-20 % faster or safer than without it, nothing above 35 % |
| Resource | nobody holds one skill down for ever, nobody stands without the means for any for more than 3 s |

## How to measure

```bash
cargo build --config 'profile.dev.opt-level=3' --features harness --bin balance
target/debug/balance chapter                       # 4 classes, 3 players, 8 seeds, both chapters: tables and the way
target/debug/balance chapter --class warden --player practised --seeds 1 --tell   # one run as a story
target/debug/balance pack skeleton,skeleton,acolyte --levels 1,5,10               # one fight on a flat field
target/debug/balance pack brute,skeleton,skeleton --rank elite --levels 8         # the first one is somebody special
target/debug/balance still skeleton,skeleton,skeleton --levels 1,10               # how long somebody lasts who only stands
target/debug/balance worth --class stalker --only rune --levels 14                # each part against its absence
```

All take `--class`, `--player`, `--seeds` (how many), `--from` (the first one) and `--threads`;
`chapter` also takes `--chapter 1` or `--chapter 2` (or the variable `CHAPTER`), `--limit` (minutes
after which a run is given up) and `--wander` (which share of the roads into the wilderness is followed:
0 keeps to the story). The data is read when the program starts: `BEVY_ASSET_ROOT` can point to a folder
with other numbers.

`src/harness/player.rs` plays: it sees what the picture shows, gives the same intents and wishes as a
person, and is never told what the dice hold. `src/harness/balance/watch.rs` looks on and writes down
what happened. The rules are the game's own, sixty steps a second, without a picture. The same seed
ends the same way; one seed proves nothing, eight show a tendency.

What the columns say: `done` runs that came to the end, `min` minutes on the clock, `falls` and `level`
at the end of the chapter. `pack`, `+ch`, `+el`: seconds for a plain pack, for one with a champion and
for one with an elite. `ch`, `el` and the two bosses: seconds from their first wound to their last.
`<40%` fights in which life went below that, `lost` the life lost in a fight with a pack, `blow%` and
the next two what one blow costs of the life, from plain enemies and from the two bosses. `hits1` and
`hits2` plain strikes for a plain enemy at the beginning of the chapter and later. `dull` the longest
time without a blow on either side, `dry` how long nothing could be afforded. `flask` the share of the
flasks that was used between two rests, `each` how many of them in a fight with a pack. `worn` minutes
between two things that were better, `rare` and `legend` when the first one came and how many runs saw
one, `deals` what was bought or bettered in a visit to the merchant.
