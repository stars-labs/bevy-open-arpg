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

A boss keeps half of what it lost in a fight that the hero did not survive (`Journey::leave_wound`), and at
least three tenths of its life. Without that rule four of 32 new players fell before Nyxara again and again
until the forty minutes were over; with it all 96 heroes come through both chapters.

"Before" is the same player with the numbers the game had before anything was measured. Seconds and
shares are means over all fights of a row.

### Chapter I, The Ashen Reliquary

| Who | through | min | falls | level | pack, +champion, +elite s | Vhal, Malrec s | life lost a pack % | strikes, first, later | blow: plain, Vhal, Malrec % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 6.6 | 0.9 | 11.8 | 6 / 9 / 14 | 22 / 87 | 88 | 2.7 / 1.9 | 7 / 13 / 13 | 0.73 | 0.6 |
| Warden, practised | 8/8 | 6.8 | 0.2 | 11.9 | 3 / 8 / 16 | 52 / 78 | 39 | 2.5 / 1.8 | 7 / 16 / 10 | 0.33 | 0.5 |
| Warden, good | 8/8 | 6.2 | 0.0 | 11.5 | 3 / 8 / 16 | 55 / 90 | 35 | 2.4 / 1.6 | 7 / 14 / 9 | 0.31 | 0.5 |
| Stalker, new | 8/8 | 6.9 | 0.5 | 11.5 | 3 / 10 / 20 | 49 / 99 | 59 | 3.4 / 2.8 | 10 / 18 / 18 | 0.45 | 0.7 |
| Stalker, practised | 8/8 | 6.9 | 0.0 | 12.0 | 3 / 8 / 14 | 48 / 77 | 19 | 3.3 / 2.5 | 9 / 19 / 14 | 0.05 | 0.5 |
| Stalker, good | 8/8 | 6.4 | 0.0 | 11.8 | 3 / 11 / 19 | 49 / 84 | 12 | 3.4 / 2.6 | 9 / 20 / 12 | 0.02 | 0.5 |
| Embercaller, new | 8/8 | 7.1 | 2.1 | 12.0 | 3 / 8 / 15 | 32 / 67 | 80 | 3.4 / 3.1 | 14 / 20 / 23 | 0.75 | 0.6 |
| Embercaller, practised | 8/8 | 7.1 | 0.1 | 11.9 | 3 / 9 / 11 | 52 / 74 | 22 | 3.6 / 2.6 | 11 / 29 / 15 | 0.23 | 0.5 |
| Embercaller, good | 8/8 | 7.3 | 0.0 | 12.0 | 3 / 10 / 12 | 59 / 97 | 9 | 3.4 / 2.7 | 12 / 29 / 13 | 0.08 | 0.5 |
| Soulbinder, new | 8/8 | 7.1 | 1.0 | 12.0 | 3 / 11 / 17 | 30 / 129 | 69 | 4.2 / 3.6 | 11 / 18 / 21 | 0.62 | 0.6 |
| Soulbinder, practised | 8/8 | 7.3 | 0.0 | 11.9 | 3 / 10 / 12 | 49 / 93 | 16 | 4.1 / 3.2 | 11 / 24 / 14 | 0.13 | 0.5 |
| Soulbinder, good | 8/8 | 8.3 | 0.0 | 12.0 | 3 / 10 / 14 | 47 / 115 | 5 | 3.8 / 3.1 | 9 / 22 / 14 | 0.03 | 0.6 |
| **All, new** | 32/32 | 6.9 | 1.1 | 11.8 | 3 / 10 / 17 | 33 / 87 | 74 | 3.5 / 2.9 | 10 / 17 / 18 | 0.63 | 0.6 |
| **All, practised** | 32/32 | 7.0 | 0.1 | 11.9 | 3 / 8 / 13 | 50 / 77 | 23 | 3.4 / 2.6 | 9 / 21 / 13 | 0.18 | 0.5 |
| **All, good** | 32/32 | 7.0 | 0.0 | 11.8 | 3 / 10 / 14 | 49 / 91 | 14 | 3.3 / 2.6 | 9 / 19 / 12 | 0.10 | 0.5 |
| Before: all, new | 31/32 | 4.2 | 0.2 | 11.6 | 2 / 5 / 12 | 19 / 24 | 31 | 2.1 / 1.6 | 9 / 21 / 12 | 0.19 | 0.4 |
| Before: all, practised | 30/32 | 4.8 | 0.0 | 12.0 | 3 / 4 / 10 | 17 / 18 | 7 | 2.1 / 1.5 | 7 / 19 / 8 | 0.01 | 0.3 |
| Before: all, good | 32/32 | 4.7 | 0.0 | 11.9 | 2 / 4 / 11 | 16 / 22 | 4 | 2.0 / 1.5 | 7 / 16 / 8 | 0.00 | 0.3 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| road_a | 1 | 4 | 1 | 2 | 3 |
| road_b | 5 | 4 | 2 | 2 | 1 |
| crossing | 38 | 100 (0.1) | 15 | 35 | 22 |
| sanctum | 109 (0.2) | 136 (0.6) | 36 | 101 (0.1) | 48 |
| chapel_b | 18 | 94 (0.1) | 3 | 26 | 27 |
| chapel_a | 9 | 24 | 2 | 9 | 9 |
| cache | 70 | 42 | 4 | 11 | 1 |
| field_a | 8 | 8 | 4 | 9 | 17 |
| field_b | 36 | 22 | 10 | 19 | 3 |
| rift | - | - | 1 | 4 | 2 |
| wild | 4 | 11 | 1 | 2 | 1 |
| nave_a | 2 | 4 | 3 | 5 | 1 |
| nave_b | 27 | 53 | 7 | 7 | 9 |
| malrec | 65 | 230 (0.3) | 10 | 64 | 31 |

### Chapter II, The Hollow Bastion

| Who | through | min | falls | level | pack, +champion, +elite s | Vesper, Nyxara s | life lost a pack % | strikes, first, later | blow: plain, Vesper, Nyxara % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 9.4 | 0.4 | 19.0 | 5 / 12 / 10 | 106 / 103 | 63 | 2.5 / 3.2 | 6 / 12 / 13 | 0.29 | 1.5 |
| Warden, practised | 8/8 | 8.3 | 0.0 | 19.0 | 4 / 10 / 13 | 72 / 101 | 11 | 3.5 / 2.9 | 5 / 10 / 10 | 0.03 | 1.4 |
| Warden, good | 8/8 | 8.9 | 0.0 | 19.0 | 5 / 9 / 11 | 93 / 119 | 11 | 2.5 / 2.8 | 5 / 11 / 10 | 0.09 | 1.3 |
| Stalker, new | 8/8 | 9.6 | 0.4 | 18.6 | 4 / 13 / 11 | 112 / 153 | 65 | 4.6 / 4.5 | 8 / 16 / 17 | 0.32 | 1.2 |
| Stalker, practised | 8/8 | 8.9 | 0.0 | 19.0 | 4 / 11 / 12 | 80 / 131 | 20 | 4.6 / 4.3 | 7 / 16 / 14 | 0.03 | 1.3 |
| Stalker, good | 8/8 | 9.5 | 0.0 | 19.0 | 4 / 11 / 8 | 93 / 128 | 13 | 5.1 / 4.0 | 7 / 15 / 13 | 0.05 | 1.6 |
| Embercaller, new | 8/8 | 8.8 | 1.5 | 19.0 | 5 / 10 / 12 | 72 / 94 | 65 | 4.2 / 4.8 | 10 / 21 / 20 | 0.48 | 1.4 |
| Embercaller, practised | 8/8 | 7.8 | 0.0 | 19.1 | 4 / 8 / 7 | 64 / 85 | 6 | 4.2 / 4.1 | 8 / 16 / 14 | 0.02 | 1.4 |
| Embercaller, good | 8/8 | 8.0 | 0.0 | 19.0 | 4 / 10 / 8 | 54 / 81 | 3 | 4.3 / 4.3 | 8 / 16 / 14 | 0.04 | 1.6 |
| Soulbinder, new | 8/8 | 10.9 | 1.0 | 19.0 | 5 / 14 / 18 | 111 / 137 | 53 | 7.1 / 5.0 | 8 / 18 / 17 | 0.47 | 1.1 |
| Soulbinder, practised | 8/8 | 10.2 | 0.1 | 19.0 | 5 / 13 / 15 | 84 / 107 | 8 | 5.5 / 4.5 | 7 / 15 / 12 | 0.06 | 1.4 |
| Soulbinder, good | 8/8 | 10.1 | 0.0 | 19.0 | 6 / 14 / 19 | 98 / 135 | 2 | 5.6 / 4.8 | 7 / 14 / 12 | 0.01 | 2.0 |
| **All, new** | 32/32 | 9.7 | 0.8 | 18.9 | 5 / 12 / 13 | 102 / 112 | 61 | 4.7 / 4.4 | 8 / 16 / 16 | 0.39 | 1.3 |
| **All, practised** | 32/32 | 8.8 | 0.0 | 19.0 | 4 / 11 / 13 | 72 / 107 | 11 | 4.6 / 4.0 | 6 / 14 / 12 | 0.04 | 1.4 |
| **All, good** | 32/32 | 9.1 | 0.0 | 19.0 | 4 / 11 / 11 | 91 / 119 | 7 | 4.2 / 4.0 | 6 / 14 / 12 | 0.05 | 1.6 |
| Before: all, new | 26/31 | 8.3 | 3.4 | 18.9 | 4 / 6 / 11 | 26 / 49 | 47 | 3.4 / 3.2 | 5 / 9 / 9 | 0.25 | 1.0 |
| Before: all, practised | 26/30 | 8.2 | 0.2 | 19.0 | 3 / 6 / 10 | 24 / 44 | 14 | 3.6 / 3.0 | 4 / 8 / 7 | 0.12 | 1.5 |
| Before: all, good | 31/32 | 5.9 | 0.2 | 19.0 | 4 / 6 / 9 | 23 / 45 | 13 | 3.1 / 3.1 | 4 / 8 / 7 | 0.14 | 1.2 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| wild | 3 | 7 | 1 | 3 | 1 |
| road_a | 0 | 0 | 0 | 0 | 0 |
| road_b | 2 | 6 | 0 | 1 | 0 |
| court | 0 | 1 | 0 | 0 | 1 |
| choir_a | 5 | 15 | 3 | 1 | 5 |
| choir_b | 17 | 33 | 5 | 3 | 3 |
| bells | 2 | 5 | 0 | 4 | 5 |
| vesper | 126 (0.6) | 235 (0.2) | 98 (0.1) | 55 | 43 |
| bridge_b | 4 | 33 | 1 | 5 | 1 |
| bridge_a | 1 | 11 | 0 | 2 | 0 |
| rampart | - | - | 0 | 0 | 0 |
| garden | - | - | 0 | 0 | 0 |
| rift | 3 | 7 | 1 | 1 | 0 |
| hall | 3 | 8 | 0 | 2 | 1 |
| nyxara | 170 (2.7) | 329 (0.6) | 93 (0.1) | 91 | 49 |

### Outside the curve

- **The clock.** The practised player needs 7 minutes for chapter I and 9 for chapter II, not 12-16 and
  20-40 in all. It never hesitates, never looks for the way and reads nothing, so a person takes longer.
  More life for the enemies would not mend the rest: a plain one already takes as many strikes as it
  should. A longer chapter needs more to do.
- **Plain packs** fall in 2-5 s from the first wound to the last, not in 6-14: skills for groups reach all
  of them at once.
- **Bosses.** Malrec falls to the practised player after 77 s in the mean, at the lower end; Nyxara takes 107 s.
- **Blows of the bosses.** Vhal's cost the practised player 21 % of the life, as they should. Malrec's,
  Vesper's and Nyxara's cost only 12-14 % in the mean over everything of theirs that hits, small shots
  included, not 18-35 %.
- **Falls of the new player** in chapter II: 0.8, at the lower end of what is wanted; nearly all of them
  before Nyxara and Vesper.
- **Blows of plain enemies** cost the Embercaller and the Soulbinder 11 % in chapter I, not 4-9 %.
- **Flasks.** The practised player uses 19 % of them between two rests in chapter I and 3 % in chapter II,
  not 40-70 %; the new one 73 % and 87 %.
- **Something better to wear** turns up every half minute in chapter I and every one to two minutes in
  chapter II, not every two to three.
- **The merchant** brings three to five decisions a visit, not two or three.
- **Plain enemies of chapter II** take the practised player 4.0-4.6 strikes, not 2-4.
- **Standing still** among three skeletons, an acolyte and a marksman ends after 7-10 s, close to the 5-9 it
  should be; the Soulbinder lasts 13-17 s, because the spirit draws them off.
- **Skills, runes, talents and virtues.** At level 12, measured before the last change of the enemies' life,
  none of the 196 parts makes fights more than 35 % faster. Two save more than 35 % of the wounds: the
  Warden's virtue `SoulHunt` (49 %) and the Embercaller's `ashlance` (50 %, its damage is lower since then).
  60 show less than 3 % of either: 30 runes, of which 18 heal or wash off, 18 talents, 8 virtues, and the
  skills to get away with (`vault`, `ashstep`, `ward`, `exchange`). A fight on a flat field does not show
  what healing and getting away are good for; the talents and the other runes deserve a look.
