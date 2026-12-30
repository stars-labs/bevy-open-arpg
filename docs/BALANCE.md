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
ends chapter I the same way; chapter II begins after as many frames as its files take to load, and is a new
sample every time. One seed proves nothing, eight show a tendency.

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
| Warden, new | 8/8 | 8.7 | 1.5 | 11.0 | 6 / 13 / 13 | 32 / 105 | 102 | 2.9 / 3.3 | 9 / 10 / 14 | 0.79 | 1.0 |
| Warden, practised | 8/8 | 8.6 | 0.5 | 11.1 | 5 / 11 / 15 | 31 / 81 | 43 | 2.7 / 3.0 | 9 / 7 / 10 | 0.32 | 0.6 |
| Warden, good | 8/8 | 8.0 | 0.0 | 11.0 | 6 / 13 / 14 | 22 / 94 | 34 | 2.7 / 2.8 | 8 / 6 / 10 | 0.33 | 0.6 |
| Stalker, new | 8/8 | 11.6 | 5.1 | 11.5 | 7 / 14 / 24 | 45 / 94 | 92 | 4.1 / 5.4 | 11 / 13 / 18 | 0.83 | 1.2 |
| Stalker, practised | 8/8 | 8.9 | 0.0 | 11.2 | 5 / 12 / 18 | 33 / 93 | 23 | 4.1 / 4.0 | 11 / 10 / 13 | 0.12 | 0.6 |
| Stalker, good | 8/8 | 9.0 | 0.0 | 11.2 | 5 / 12 / 15 | 27 / 85 | 15 | 4.1 / 4.6 | 11 / 10 / 13 | 0.12 | 0.6 |
| Embercaller, new | 8/8 | 11.1 | 4.8 | 11.5 | 5 / 13 / 23 | 35 / 59 | 83 | 4.3 / 5.2 | 13 / 15 / 21 | 0.74 | 1.2 |
| Embercaller, practised | 8/8 | 8.2 | 0.0 | 11.1 | 4 / 13 / 14 | 31 / 77 | 22 | 4.1 / 4.6 | 13 / 12 / 14 | 0.20 | 0.6 |
| Embercaller, good | 8/8 | 8.9 | 0.2 | 11.2 | 5 / 12 / 15 | 29 / 87 | 10 | 4.1 / 4.3 | 14 / 10 / 14 | 0.12 | 0.6 |
| Soulbinder, new | 8/8 | 10.2 | 1.8 | 11.1 | 6 / 15 / 17 | 36 / 120 | 58 | 4.9 / 5.6 | 12 / 12 / 22 | 0.48 | 1.1 |
| Soulbinder, practised | 8/8 | 9.4 | 0.0 | 11.1 | 6 / 13 / 19 | 29 / 85 | 12 | 4.7 / 5.6 | 13 / 9 / 15 | 0.07 | 0.8 |
| Soulbinder, good | 8/8 | 10.1 | 0.0 | 11.2 | 6 / 13 / 17 | 33 / 118 | 7 | 4.8 / 5.0 | 12 / 9 / 14 | 0.08 | 0.8 |
| **All, new** | 32/32 | 10.4 | 3.3 | 11.3 | 6 / 14 / 19 | 35 / 89 | 83 | 4.1 / 5.0 | 11 / 13 / 18 | 0.71 | 1.1 |
| **All, practised** | 32/32 | 8.8 | 0.1 | 11.2 | 5 / 12 / 16 | 30 / 85 | 24 | 3.9 / 4.3 | 11 / 9 / 13 | 0.17 | 0.7 |
| **All, good** | 32/32 | 9.0 | 0.1 | 11.2 | 5 / 13 / 15 | 27 / 93 | 15 | 3.9 / 4.3 | 11 / 8 / 12 | 0.15 | 0.7 |
| Before: all, new | 31/32 | 4.2 | 0.2 | 11.6 | 2 / 5 / 12 | 19 / 24 | 31 | 2.1 / 1.6 | 9 / 21 / 12 | 0.19 | 0.4 |
| Before: all, practised | 30/32 | 4.8 | 0.0 | 12.0 | 3 / 4 / 10 | 17 / 18 | 7 | 2.1 / 1.5 | 7 / 19 / 8 | 0.01 | 0.3 |
| Before: all, good | 32/32 | 4.7 | 0.0 | 11.9 | 2 / 4 / 11 | 16 / 22 | 4 | 2.0 / 1.5 | 7 / 16 / 8 | 0.00 | 0.3 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| road_a | 1 | 4 | 1 | 1 | 1 |
| road_b | 5 | 16 | 2 | 8 | 5 |
| crossing | 38 | 125 (0.2) | 15 | 38 | 29 |
| sanctum | 109 (0.2) | 74 (0.1) | 36 | 10 | 4 |
| chapel_b | 18 | 128 (0.3) | 3 | 80 | 60 (0.1) |
| chapel_a | 9 | 15 | 2 | 10 | 3 |
| cache | 70 | 157 (1.4) | 4 | 44 | 30 |
| field_a | 8 | 40 (0.1) | 4 | 53 (0.1) | 48 |
| field_b | 36 | 93 (0.2) | 10 | 33 | 13 |
| rift | - | 8 | 1 | 1 | 2 |
| wild | 4 | 26 | 1 | 9 | 5 |
| nave_a | 2 | 30 | 3 | 3 | 5 |
| nave_b | 27 | 89 (0.1) | 7 | 7 | 5 |
| malrec | 65 | 218 (0.8) | 10 | 77 | 25 |

### Chapter II, The Hollow Bastion

| Who | through | min | falls | level | pack, +champion, +elite s | Vesper, Nyxara s | life lost a pack % | strikes, first, later | blow: plain, Vesper, Nyxara % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 11.5 | 0.9 | 18.0 | 7 / 14 / 20 | 71 / 107 | 81 | 4.2 / 4.8 | 8 / 12 / 14 | 0.55 | 1.4 |
| Warden, practised | 8/8 | 11.6 | 0.0 | 18.2 | 5 / 12 / 12 | 60 / 90 | 26 | 3.8 / 4.6 | 7 / 9 / 10 | 0.07 | 1.6 |
| Warden, good | 8/8 | 11.7 | 0.0 | 18.0 | 6 / 15 / 17 | 77 / 119 | 14 | 3.6 / 4.9 | 7 / 10 / 10 | 0.06 | 1.6 |
| Stalker, new | 8/8 | 11.8 | 0.6 | 18.2 | 7 / 18 / 19 | 94 / 115 | 58 | 7.2 / 7.4 | 10 / 16 / 17 | 0.35 | 1.9 |
| Stalker, practised | 8/8 | 10.9 | 0.0 | 18.4 | 5 / 15 / 13 | 73 / 100 | 14 | 7.4 / 5.9 | 9 / 12 / 12 | 0.01 | 1.6 |
| Stalker, good | 8/8 | 10.3 | 0.0 | 18.2 | 5 / 12 / 15 | 75 / 101 | 11 | 6.1 / 6.4 | 9 / 13 / 12 | 0.00 | 2.1 |
| Embercaller, new | 8/8 | 10.1 | 0.8 | 18.1 | 5 / 16 / 14 | 55 / 89 | 50 | 7.5 / 7.4 | 12 / 18 / 19 | 0.33 | 1.4 |
| Embercaller, practised | 8/8 | 10.0 | 0.0 | 18.0 | 5 / 13 / 12 | 65 / 92 | 5 | 7.2 / 7.4 | 12 / 15 / 14 | 0.00 | 1.5 |
| Embercaller, good | 8/8 | 9.1 | 0.0 | 18.2 | 5 / 9 / 10 | 55 / 88 | 2 | 6.0 / 7.0 | 11 / 13 / 14 | 0.00 | 1.8 |
| Soulbinder, new | 8/8 | 12.7 | 0.5 | 18.2 | 8 / 22 / 27 | 84 / 140 | 46 | 7.2 / 7.8 | 11 / 16 / 17 | 0.30 | 1.5 |
| Soulbinder, practised | 8/8 | 13.3 | 0.0 | 18.1 | 7 / 18 / 28 | 80 / 124 | 4 | 7.2 / 8.4 | 10 / 12 / 11 | 0.01 | 1.8 |
| Soulbinder, good | 8/8 | 13.4 | 0.0 | 18.1 | 8 / 20 / 28 | 84 / 149 | 1 | 7.8 / 7.9 | 10 / 13 / 12 | 0.00 | 2.1 |
| **All, new** | 32/32 | 11.5 | 0.7 | 18.2 | 6 / 17 / 19 | 72 / 108 | 59 | 6.4 / 6.9 | 10 / 16 / 16 | 0.38 | 1.6 |
| **All, practised** | 32/32 | 11.4 | 0.0 | 18.2 | 5 / 15 / 16 | 72 / 100 | 12 | 6.5 / 6.6 | 8 / 12 / 12 | 0.02 | 1.6 |
| **All, good** | 32/32 | 11.2 | 0.0 | 18.2 | 6 / 13 / 17 | 74 / 108 | 7 | 5.8 / 6.6 | 8 / 12 / 12 | 0.01 | 1.9 |
| Before: all, new | 26/31 | 8.3 | 3.4 | 18.9 | 4 / 6 / 11 | 26 / 49 | 47 | 3.4 / 3.2 | 5 / 9 / 9 | 0.25 | 1.0 |
| Before: all, practised | 26/30 | 8.2 | 0.2 | 19.0 | 3 / 6 / 10 | 24 / 44 | 14 | 3.6 / 3.0 | 4 / 8 / 7 | 0.12 | 1.5 |
| Before: all, good | 31/32 | 5.9 | 0.2 | 19.0 | 4 / 6 / 9 | 23 / 45 | 13 | 3.1 / 3.1 | 4 / 8 / 7 | 0.14 | 1.2 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| wild | 3 | 17 | 1 | 7 | 11 |
| road_a | 0 | 0 | 0 | 0 | 0 |
| road_b | 2 | 7 | 0 | 1 | 1 |
| court | 0 | 14 | 0 | 9 | 1 |
| choir_a | 5 | 90 (0.1) | 3 | 34 | 14 |
| choir_b | 17 | 83 | 5 | 13 | 7 |
| ossuary | - | 27 (0.1) | - | 12 | 7 |
| bells | 2 | 23 | 0 | 8 | 4 |
| vesper | 126 (0.6) | 173 (0.1) | 98 (0.1) | 33 | 25 |
| bridge_b | 4 | 74 | 1 | 17 | 8 |
| bridge_a | 1 | 6 | 0 | 5 | 0 |
| rampart | - | 1 | 0 | 5 | 2 |
| garden | - | 29 | 0 | 10 | 0 |
| rift | 3 | 10 | 1 | 1 | 1 |
| hall | 3 | 43 | 0 | 4 | 4 |
| nyxara | 170 (2.7) | 311 (0.5) | 93 (0.1) | 63 | 39 |

### Outside the curve

- **The clock.** The practised player needs 9 minutes for chapter I, not 12-16, and 11 for chapter II:
  20 in all, the lower end of what is wanted. It never hesitates, never looks for the way and reads nothing,
  so a person takes longer. More life for the enemies would not mend the rest: a plain one already takes as
  many strikes as it should. A longer chapter needs more to do.
- **Plain packs** fall in 4-7 s from the first wound to the last, not in 6-14: skills for groups reach all
  of them at once. Champions take 11-13 s and elites 15-18 s, a little above 6-10 and 10-16.
- **Vhal** falls to the practised player after 30 s, not 45-70. Malrec (85 s) and Nyxara (100 s) last as long
  as they should.
- **Blows of the bosses** cost the practised player 9-13 % in the mean over everything of theirs that hits,
  small shots included, not 18-35 %.
- **Falls of the new player** in chapter I: 1.5 to 1.8 for the Warden and the Soulbinder, but about 5 for the
  Stalker and the Embercaller, more than the 1-4 that are wanted and further apart than one fall. In chapter II
  0.7, most of them before Nyxara.
- **Blows of plain enemies** cost all but the Warden 11-13 % in chapter I and 9-12 % in chapter II, not 4-9 %.
- **Flasks.** The practised player uses 19 % of them between two rests in chapter I and 3 % in chapter II,
  not 40-70 %; the new one 60 % and 82 %.
- **Something better to wear** turns up every forty seconds in chapter I and every one and a half to two
  minutes in chapter II, not every two to three.
- **The merchant** brings three to five decisions a visit, not two or three.
- **Plain enemies of chapter II** take the practised player six to seven strikes, not 2-4; only the Warden
  needs about four.
- **Standing still** among three skeletons, an acolyte and a marksman ends after 5.5-8 s, as it should; the
  Soulbinder lasts 8-10 s, because the spirit draws them off.
- **Skills, runes, talents and virtues.** At level 12, measured before the last change of the enemies' life,
  none of the 196 parts makes fights more than 35 % faster. Two save more than 35 % of the wounds: the
  Warden's virtue `SoulHunt` (49 %) and the Embercaller's `ashlance` (50 %, its damage is lower since then).
  60 show less than 3 % of either: 30 runes, of which 18 heal or wash off, 18 talents, 8 virtues, and the
  skills to get away with (`vault`, `ashstep`, `ward`, `exchange`). A fight on a flat field does not show
  what healing and getting away are good for; the talents and the other runes deserve a look.
