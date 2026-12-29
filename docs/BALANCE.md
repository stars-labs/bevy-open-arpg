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
target/debug/balance chapter                                                      # 4 classes, 3 players, 8 seeds, both chapters: tables and the way
target/debug/balance chapter --class warden --player practised --seeds 1 --tell   # one run as a story
target/debug/balance pack skeleton,skeleton,acolyte --levels 1,5,10               # one fight on a flat field
target/debug/balance pack brute,skeleton,skeleton --rank elite --levels 8         # the first one is somebody special
target/debug/balance still skeleton,skeleton,skeleton,acolyte,marksman            # how long somebody lasts who only stands
target/debug/balance worth --class stalker --only rune --levels 14                # each part against its absence
```

All take `--class`, `--player`, `--seeds` (how many), `--from` (the first one) and `--threads`;
`chapter` and `pack` also `--tell` (every run as a story, every wound of a fight). `chapter` takes
`--chapter 1` or `--chapter 2` as well (or the variable `CHAPTER`), `--limit` (minutes after which a run
is given up) and `--wander` (which share of the roads into the wilderness is followed: 0 keeps to the
story). The data is read when the program starts: `BEVY_ASSET_ROOT` can point to a folder with other
numbers.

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

## Measured last

Eight seeds for each class and each player, 96 heroes, each sent through both chapters, at most forty
minutes a chapter:

```bash
target/debug/balance chapter --limit 40
```

"Before" is the same player with the numbers the game had before anything was measured. Seconds and
shares are means over all fights of a row.

### Chapter I, The Ashen Reliquary

| Who | through | min | falls | level | pack, +champion, +elite s | Vhal, Malrec s | life lost a pack % | strikes, first, later | blow: plain, Vhal, Malrec % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 6.9 | 1.5 | 11.5 | 3 / 7 / 19 | 33 / 94 | 114 | 2.7 / 2.0 | 8 / 13 / 13 | 0.89 | 0.6 |
| Warden, practised | 8/8 | 6.9 | 0.1 | 12.1 | 3 / 8 / 10 | 51 / 68 | 34 | 2.6 / 1.9 | 7 / 15 / 10 | 0.29 | 0.4 |
| Warden, good | 8/8 | 6.7 | 0.0 | 11.8 | 5 / 7 / 11 | 55 / 83 | 25 | 2.4 / 1.6 | 7 / 12 / 9 | 0.27 | 0.5 |
| Stalker, new | 8/8 | 8.3 | 1.4 | 12.0 | 3 / 12 / 20 | 47 / 108 | 72 | 3.3 / 2.9 | 10 / 17 / 16 | 0.61 | 0.8 |
| Stalker, practised | 8/8 | 7.3 | 0.0 | 12.1 | 3 / 10 / 14 | 52 / 69 | 18 | 3.3 / 3.0 | 9 / 20 / 12 | 0.07 | 0.5 |
| Stalker, good | 8/8 | 7.7 | 0.0 | 12.4 | 4 / 8 / 16 | 48 / 84 | 13 | 3.4 / 2.8 | 9 / 20 / 11 | 0.05 | 0.5 |
| Embercaller, new | 8/8 | 8.1 | 2.0 | 12.4 | 3 / 7 / 13 | 37 / 85 | 75 | 3.5 / 3.1 | 12 / 19 / 18 | 0.73 | 0.6 |
| Embercaller, practised | 8/8 | 7.3 | 0.0 | 12.2 | 2 / 9 / 15 | 58 / 81 | 15 | 3.6 / 2.5 | 11 / 29 / 12 | 0.12 | 0.5 |
| Embercaller, good | 8/8 | 7.8 | 0.0 | 12.2 | 3 / 8 / 10 | 58 / 102 | 5 | 3.4 / 2.5 | 11 / 27 / 12 | 0.04 | 0.6 |
| Soulbinder, new | 8/8 | 7.8 | 1.2 | 11.5 | 4 / 11 / 18 | 44 / 112 | 68 | 4.2 / 3.6 | 11 / 18 / 19 | 0.58 | 0.7 |
| Soulbinder, practised | 8/8 | 7.8 | 0.0 | 12.1 | 3 / 9 / 13 | 50 / 92 | 14 | 4.0 / 2.9 | 11 / 24 / 12 | 0.13 | 0.5 |
| Soulbinder, good | 8/8 | 7.2 | 0.0 | 11.6 | 3 / 9 / 18 | 50 / 96 | 8 | 3.9 / 3.1 | 9 / 23 / 12 | 0.06 | 0.5 |
| **All, new** | 32/32 | 7.8 | 1.5 | 11.8 | 3 / 9 / 16 | 42 / 94 | 80 | 3.5 / 3.0 | 10 / 16 / 16 | 0.69 | 0.7 |
| **All, practised** | 32/32 | 7.3 | 0.0 | 12.2 | 3 / 9 / 13 | 51 / 78 | 19 | 3.4 / 2.6 | 9 / 21 / 12 | 0.14 | 0.5 |
| **All, good** | 32/32 | 7.3 | 0.0 | 12.0 | 3 / 8 / 15 | 50 / 86 | 12 | 3.3 / 2.6 | 8 / 17 / 11 | 0.10 | 0.5 |
| Before: all, new | 31/32 | 4.2 | 0.2 | 11.6 | 2 / 5 / 12 | 19 / 24 | 31 | 2.1 / 1.6 | 9 / 21 / 12 | 0.19 | 0.4 |
| Before: all, practised | 30/32 | 4.8 | 0.0 | 12.0 | 3 / 4 / 10 | 17 / 18 | 7 | 2.1 / 1.5 | 7 / 19 / 8 | 0.01 | 0.3 |
| Before: all, good | 32/32 | 4.7 | 0.0 | 11.9 | 2 / 4 / 11 | 16 / 22 | 4 | 2.0 / 1.5 | 7 / 16 / 8 | 0.00 | 0.3 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| road_a | 1 | 4 | 1 | 2 | 3 |
| road_b | 5 | 4 | 2 | 2 | 1 |
| crossing | 38 | 101 | 15 | 35 | 22 |
| sanctum | 109 (0.2) | 151 (0.7) | 36 | 97 | 54 |
| chapel_b | 18 | 108 | 3 | 26 | 21 |
| chapel_a | 9 | 29 | 2 | 10 | 6 |
| cache | 70 | 45 | 4 | 4 | 3 |
| field_a | 8 | 19 | 4 | 8 | 11 |
| field_b | 36 | 35 | 10 | 23 | 7 |
| rift | - | - | 1 | 0 | 0 |
| wild | 4 | 4 | 1 | 2 | 1 |
| nave_a | 2 | 1 | 3 | 2 | 0 |
| nave_b | 27 | 45 | 7 | 6 | 7 |
| malrec | 65 | 238 (0.7) | 10 | 43 | 32 |

### Chapter II, The Hollow Bastion

| Who | through | min | falls | level | pack, +champion, +elite s | Vesper, Nyxara s | life lost a pack % | strikes, first, later | blow: plain, Vesper, Nyxara % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 7/8 | 8.1 | 0.0 | 18.7 | 5 / 12 / 10 | 86 / 131 | 51 | 3.4 / 3.1 | 5 / 9 / 11 | 0.15 | 1.2 |
| Warden, practised | 8/8 | 8.7 | 0.0 | 18.9 | 5 / 11 / 9 | 73 / 124 | 15 | 2.8 / 2.8 | 4 / 8 / 7 | 0.08 | 1.7 |
| Warden, good | 8/8 | 9.7 | 0.0 | 19.0 | 4 / 10 / 10 | 79 / 132 | 11 | 3.2 / 2.8 | 4 / 7 / 8 | 0.04 | 2.1 |
| Stalker, new | 8/8 | 11.0 | 0.9 | 18.9 | 5 / 13 / 14 | 107 / 137 | 60 | 5.6 / 4.7 | 6 / 12 / 13 | 0.50 | 1.2 |
| Stalker, practised | 8/8 | 8.8 | 0.0 | 19.0 | 3 / 10 / 9 | 75 / 132 | 19 | 4.7 / 4.2 | 6 / 10 / 10 | 0.08 | 1.4 |
| Stalker, good | 8/8 | 8.3 | 0.0 | 19.2 | 4 / 11 / 11 | 75 / 110 | 8 | 4.0 / 4.1 | 5 / 10 / 10 | 0.01 | 2.1 |
| Embercaller, new | 8/8 | 7.8 | 0.2 | 19.1 | 4 / 9 / 10 | 79 / 104 | 32 | 4.9 / 3.9 | 7 / 12 / 15 | 0.20 | 1.3 |
| Embercaller, practised | 8/8 | 8.4 | 0.0 | 19.1 | 3 / 8 / 8 | 59 / 100 | 3 | 4.6 / 4.1 | 6 / 10 / 11 | 0.01 | 1.4 |
| Embercaller, good | 7/8 | 8.0 | 0.0 | 19.1 | 3 / 10 / 5 | 63 / 83 | 1 | 3.2 / 4.2 | 6 / 10 / 11 | 0.00 | 1.3 |
| Soulbinder, new | 8/8 | 11.4 | 0.1 | 18.8 | 6 / 16 / 21 | 110 / 186 | 33 | 5.5 / 5.6 | 6 / 12 / 13 | 0.21 | 1.2 |
| Soulbinder, practised | 8/8 | 11.1 | 0.1 | 19.2 | 5 / 13 / 14 | 66 / 153 | 8 | 4.7 / 5.0 | 6 / 10 / 9 | 0.08 | 2.2 |
| Soulbinder, good | 8/8 | 10.6 | 0.0 | 19.0 | 5 / 13 / 14 | 93 / 140 | 2 | 5.3 / 4.8 | 6 / 10 / 10 | 0.01 | 2.9 |
| **All, new** | 31/32 | 9.6 | 0.3 | 18.9 | 5 / 13 / 14 | 95 / 134 | 44 | 4.8 / 4.4 | 6 / 11 / 13 | 0.27 | 1.2 |
| **All, practised** | 32/32 | 9.2 | 0.0 | 19.1 | 4 / 11 / 11 | 66 / 122 | 11 | 4.1 / 4.1 | 5 / 10 / 9 | 0.06 | 1.7 |
| **All, good** | 31/32 | 9.2 | 0.0 | 19.1 | 4 / 11 / 11 | 76 / 123 | 5 | 4.1 / 4.0 | 5 / 9 / 9 | 0.01 | 2.1 |
| Before: all, new | 26/31 | 8.3 | 3.4 | 18.9 | 4 / 6 / 11 | 26 / 49 | 47 | 3.4 / 3.2 | 5 / 9 / 9 | 0.25 | 1.0 |
| Before: all, practised | 26/30 | 8.2 | 0.2 | 19.0 | 3 / 6 / 10 | 24 / 44 | 14 | 3.6 / 3.0 | 4 / 8 / 7 | 0.12 | 1.5 |
| Before: all, good | 31/32 | 5.9 | 0.2 | 19.0 | 4 / 6 / 9 | 23 / 45 | 13 | 3.1 / 3.1 | 4 / 8 / 7 | 0.14 | 1.2 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| wild | 3 | 5 | 1 | 1 | 3 |
| road_a | 0 | 0 | 0 | 0 | 0 |
| road_b | 2 | 5 | 0 | 1 | 0 |
| court | 0 | 0 | 0 | 0 | 0 |
| choir_a | 5 | 14 | 3 | 5 | 5 |
| choir_b | 17 | 11 | 5 | 7 | 2 |
| bells | 2 | 5 | 0 | 2 | 0 |
| vesper | 126 (0.6) | 188 (0.2) | 98 (0.1) | 42 | 22 |
| bridge_b | 4 | 24 | 1 | 4 | 2 |
| bridge_a | 1 | 6 | 0 | 1 | 4 |
| rampart | - | - | 0 | 0 | 0 |
| garden | - | - | 0 | 1 | 1 |
| rift | 3 | 5 | 1 | 1 | 1 |
| hall | 3 | 7 | 0 | 1 | 1 |
| nyxara | 170 (2.7) | 312 (0.2) | 93 (0.1) | 100 | 39 |

### Outside the curve

- **The clock.** The practised player needs 7 minutes for chapter I and 9 for chapter II, not 12-16 and
  20-40 in all. It never hesitates, never looks for the way and reads nothing, so a person takes longer.
  More life for the enemies would not mend the rest: a plain one already takes as many strikes as it
  should. A longer chapter needs more to do.
- **Plain packs** fall in 2-5 s from the first wound to the last, not in 6-14: skills for groups reach all
  of them at once.
- **Bosses.** Malrec falls to the practised Warden and Stalker after 68 and 69 s, a little early; Nyxara
  takes the practised Soulbinder 153 s.
- **Blows of the bosses.** Vhal's cost the practised player 21 % of the life, as they should. Malrec's,
  Vesper's and Nyxara's cost only 9-12 % in the mean over everything of theirs that hits, small shots
  included, not 18-35 %.
- **Blows of plain enemies** cost the Embercaller and the Soulbinder 11 % in chapter I, not 4-9 %.
- **Flasks.** The practised player uses 17 % of them between two rests in chapter I and 2 % in chapter II,
  not 40-70 %; the new one 72 % and 89 %.
- **Something better to wear** turns up every half minute in chapter I and every one to two minutes in
  chapter II, not every two to three.
- **The merchant** brings three to five decisions a visit, not two or three.
- **Plain enemies of chapter II** take the practised Warden 2.8 strikes, the others 4.1-5.0, not 2-4.
- **Standing still** among three skeletons, an acolyte and a marksman ends after 7-10 s, close to the 5-9 it
  should be; the Soulbinder lasts 13-17 s, because the spirit draws them off.
- **Skills, runes, talents and virtues.** At level 12, measured before the last change of the enemies' life,
  none of the 196 parts makes fights more than 35 % faster. Two save more than 35 % of the wounds: the
  Warden's virtue `SoulHunt` (49 %) and the Embercaller's `ashlance` (50 %, its damage is lower since then).
  60 show less than 3 % of either: 30 runes, of which 18 heal or wash off, 18 talents, 8 virtues, and the
  skills to get away with (`vault`, `ashstep`, `ward`, `exchange`). A fight on a flat field does not show
  what healing and getting away are good for; the talents and the other runes deserve a look.
- **Two of the 96 heroes stop in chapter II** and never go on: the new Warden with seed 5 at (-8, -49) and
  the good Embercaller with seed 7 at (-209, 121). Whether the land holds them there or only the simulated
  player finds no way out is not known.
