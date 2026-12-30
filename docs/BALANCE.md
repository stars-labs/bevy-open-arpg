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
| A plain enemy of the hero's level | 2-4 plain strikes at every level, 2-3 on the way from the camp to the crossing |
| The way from the camp | packs of three or four, and the second waits until the first has fallen |
| A pack | 6-14 s |
| The one that stands out | a champion 6-10 s, an elite 10-16 s from the first wound to the last |
| Bosses | Vhal 45-70 s, Malrec 75-110 s, the last one 90-150 s |
| A plain enemy's blow | 4-9 % of the life |
| A boss's blow that the ground announces | 18-35 % of the life; nothing kills from full life at once |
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
`<40%` fights in which life went below that, `lost` the life lost in a fight with a pack, `blow%` and the
next two what one blow costs of the life, from plain enemies and from what the two bosses announce on the
ground; below the way, every attack of theirs with what it costs and how often it hits in a run. `hits1`
and `hits2` plain strikes for a plain enemy at the beginning of the chapter and later. `dull` the longest
time without a blow on either side, `dry` how long nothing could be afforded. `flask` the share of the
flasks that was used between two rests, `each` how many of them in a fight with a pack. `worn` minutes
between two things that were better, `rare` and `legend` when the first one came and how many runs saw
one, `deals` what was bought or bettered in a visit to the merchant.

`worth` lets the new player, who gets hurt, and the practised one, who uses what is ready, fight three
packs with a part and without it. Whoever has the part leans on it: its skill is used before all others.
The enemies are four levels above the hero (`--above`), for on an open field and in good clothes a pack of
the own level costs nothing. It prints how much faster the fight is and how much less it costs of the own
life, both with their standard error; the price is what was missing at the end, what was drunk (a flask
counts 42 %) and a fall (100 %).

## Measured last

Eight seeds for each class and each player, 96 heroes, each sent through both chapters, at most forty
minutes a chapter:

```bash
target/debug/balance chapter --limit 40
```

A boss keeps half of what it lost in a fight that the hero did not survive (`Journey::leave_wound`), and at
least three tenths of its life. Without that rule four of 32 new players fell before Nyxara again and again
until the forty minutes were over; with it all 96 heroes come through both chapters.

The announced blows of common foes begin at least 0.9 s apart (`APART` in `src/foe/mind.rs`), and the ground
shows for 2.6 s where those come out whom a taken seal rouses. The same run with both rules brings 96 of 96
heroes through both chapters. The falls in chapter I are 2.1 for the new player, 0.1 for the practised and 0.0
for the good one, the life lost at the first seal is 130, 38 and 7 %: as far from the tables below, which are
older than the two rules, as eight other seeds would be.

"Before" is the same player with the numbers the game had before anything was measured. Seconds and
shares are means over all fights of a row.

### Chapter I, The Ashen Reliquary

| Who | through | min | falls | level | pack, +champion, +elite s | Vhal, Malrec s | life lost a pack % | strikes, first, later | blow: plain, Vhal, Malrec % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 9.1 | 2.0 | 11.1 | 3 / 11 / 13 | 47 / 111 | 79 | 2.1 / 3.3 | 9 / 21 / 23 | 0.51 | 0.9 |
| Warden, practised | 8/8 | 8.3 | 0.1 | 11.1 | 3 / 10 / 11 | 51 / 88 | 29 | 2.0 / 3.0 | 8 / 14 / 14 | 0.22 | 0.6 |
| Warden, good | 8/8 | 8.2 | 0.1 | 11.2 | 3 / 9 / 12 | 46 / 78 | 20 | 2.0 / 2.7 | 8 / 15 / 15 | 0.16 | 0.6 |
| Stalker, new | 8/8 | 9.9 | 2.5 | 11.1 | 4 / 12 / 14 | 78 / 80 | 72 | 2.8 / 4.6 | 10 / 26 / 36 | 0.62 | 1.0 |
| Stalker, practised | 8/8 | 7.8 | 0.0 | 11.1 | 4 / 11 / 10 | 52 / 69 | 20 | 2.8 / 4.2 | 10 / 25 / 26 | 0.05 | 0.6 |
| Stalker, good | 8/8 | 7.9 | 0.0 | 11.0 | 3 / 11 / 12 | 54 / 73 | 12 | 2.8 / 4.0 | 11 / 18 / 26 | 0.06 | 0.6 |
| Embercaller, new | 8/8 | 10.7 | 5.1 | 11.2 | 4 / 12 / 18 | 63 / 62 | 88 | 3.0 / 4.8 | 13 / 38 / 38 | 0.72 | 1.4 |
| Embercaller, practised | 8/8 | 8.4 | 0.0 | 11.0 | 3 / 11 / 10 | 51 / 74 | 16 | 2.8 / 3.9 | 13 / 23 / 23 | 0.14 | 0.7 |
| Embercaller, good | 8/8 | 9.2 | 0.1 | 11.2 | 3 / 10 / 13 | 54 / 83 | 8 | 2.8 / 4.1 | 13 / 21 / 25 | 0.10 | 0.7 |
| Soulbinder, new | 8/8 | 11.3 | 2.4 | 11.4 | 4 / 13 / 19 | 70 / 124 | 63 | 3.4 / 6.7 | 12 / 27 / 35 | 0.50 | 1.3 |
| Soulbinder, practised | 8/8 | 10.3 | 0.0 | 11.5 | 5 / 13 / 14 | 61 / 104 | 8 | 3.3 / 5.2 | 11 / 20 / 24 | 0.03 | 0.8 |
| Soulbinder, good | 8/8 | 10.5 | 0.0 | 11.2 | 5 / 12 / 18 | 67 / 124 | 6 | 3.3 / 5.0 | 10 / 29 / 28 | 0.02 | 0.8 |
| **All, new** | 32/32 | 10.3 | 3.0 | 11.2 | 4 / 12 / 15 | 63 / 86 | 76 | 2.8 / 4.9 | 11 / 29 / 32 | 0.59 | 1.1 |
| **All, practised** | 32/32 | 8.7 | 0.0 | 11.2 | 4 / 11 / 11 | 51 / 84 | 17 | 2.7 / 4.1 | 10 / 20 / 20 | 0.10 | 0.7 |
| **All, good** | 32/32 | 9.0 | 0.1 | 11.2 | 4 / 11 / 13 | 53 / 79 | 11 | 2.7 / 4.0 | 10 / 20 / 22 | 0.08 | 0.7 |
| Before: all, new | 31/32 | 4.2 | 0.2 | 11.6 | 2 / 5 / 12 | 19 / 24 | 31 | 2.1 / 1.6 | 9 / 21 / 12 | 0.19 | 0.4 |
| Before: all, practised | 30/32 | 4.8 | 0.0 | 12.0 | 3 / 4 / 10 | 17 / 18 | 7 | 2.1 / 1.5 | 7 / 19 / 8 | 0.01 | 0.3 |
| Before: all, good | 32/32 | 4.7 | 0.0 | 11.9 | 2 / 4 / 11 | 16 / 22 | 4 | 2.0 / 1.5 | 7 / 16 / 8 | 0.00 | 0.3 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| road_a | 1 | 0 | 1 | 0 | 0 |
| road_b | 5 | 3 | 2 | 1 | 1 |
| crossing | 38 | 77 (0.1) | 15 | 14 | 14 |
| sanctum | 109 (0.2) | 129 (0.5) | 36 | 29 | 10 |
| chapel_b | 18 | 123 (0.3) | 3 | 46 | 50 |
| chapel_a | 9 | 37 (0.1) | 2 | 4 | 10 |
| cache | 70 | 128 (0.5) | 4 | 36 | 19 |
| field_a | 8 | 38 (0.1) | 4 | 40 | 23 |
| field_b | 36 | 46 (0.1) | 10 | 20 | 30 |
| rift | - | 6 | 1 | 2 | 2 |
| wild | 4 | 20 | 1 | 7 | 3 |
| nave_a | 2 | 29 | 3 | 1 | 1 |
| nave_b | 27 | 71 (0.1) | 7 | 4 | 4 |
| malrec | 65 | 208 (1.2) | 10 | 55 | 26 |

### Chapter II, The Hollow Bastion

| Who | through | min | falls | level | pack, +champion, +elite s | Vesper, Nyxara s | life lost a pack % | strikes, first, later | blow: plain, Vesper, Nyxara % | flasks a pack | better thing, min |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Warden, new | 8/8 | 10.3 | 0.6 | 18.0 | 6 / 11 / 14 | 85 / 129 | 62 | 4.5 / 4.8 | 8 / 19 / 21 | 0.25 | 1.4 |
| Warden, practised | 8/8 | 9.7 | 0.0 | 18.1 | 5 / 10 / 12 | 76 / 101 | 16 | 3.9 / 4.8 | 6 / 15 / 16 | 0.12 | 1.3 |
| Warden, good | 8/8 | 9.6 | 0.0 | 18.1 | 5 / 9 / 11 | 68 / 94 | 9 | 4.0 / 4.3 | 6 / 15 / 16 | 0.03 | 1.4 |
| Stalker, new | 8/8 | 11.4 | 2.6 | 18.2 | 6 / 15 / 16 | 70 / 77 | 63 | 5.8 / 6.6 | 11 / 28 / 31 | 0.41 | 1.4 |
| Stalker, practised | 8/8 | 9.0 | 0.0 | 18.0 | 5 / 9 / 12 | 65 / 75 | 11 | 5.4 / 5.9 | 10 / 23 / 24 | 0.02 | 1.5 |
| Stalker, good | 8/8 | 8.0 | 0.0 | 18.0 | 4 / 8 / 9 | 65 / 79 | 9 | 6.0 / 6.2 | 10 / 23 / 24 | 0.05 | 1.4 |
| Embercaller, new | 8/8 | 9.2 | 0.8 | 18.1 | 6 / 11 / 13 | 61 / 99 | 45 | 6.5 / 6.8 | 11 / 27 / 29 | 0.28 | 1.1 |
| Embercaller, practised | 8/8 | 9.0 | 0.0 | 18.1 | 4 / 10 / 10 | 60 / 88 | 4 | 5.8 / 6.0 | 10 / 21 / 23 | 0.01 | 1.6 |
| Embercaller, good | 8/8 | 9.3 | 0.0 | 18.4 | 5 / 8 / 9 | 60 / 75 | 1 | 4.7 / 6.0 | 9 / 21 / 21 | 0.00 | 1.6 |
| Soulbinder, new | 8/8 | 12.6 | 0.2 | 18.1 | 9 / 18 / 25 | 107 / 173 | 32 | 7.6 / 9.0 | 10 / 24 / 26 | 0.11 | 1.6 |
| Soulbinder, practised | 8/8 | 12.3 | 0.0 | 18.4 | 6 / 16 / 21 | 80 / 120 | 3 | 6.8 / 7.0 | 9 / 20 / 19 | 0.02 | 1.9 |
| Soulbinder, good | 8/8 | 13.1 | 0.0 | 18.2 | 6 / 17 / 21 | 105 / 137 | 2 | 6.0 / 7.5 | 10 / 19 / 19 | 0.00 | 2.6 |
| **All, new** | 32/32 | 10.9 | 1.1 | 18.1 | 6 / 14 / 16 | 82 / 114 | 50 | 6.0 / 6.8 | 10 / 24 / 26 | 0.27 | 1.4 |
| **All, practised** | 32/32 | 10.0 | 0.0 | 18.2 | 5 / 11 / 13 | 72 / 97 | 8 | 5.5 / 6.0 | 8 / 19 / 19 | 0.04 | 1.6 |
| **All, good** | 32/32 | 10.0 | 0.0 | 18.2 | 5 / 10 / 12 | 69 / 97 | 5 | 5.2 / 6.0 | 8 / 19 / 19 | 0.02 | 1.8 |
| Before: all, new | 26/31 | 8.3 | 3.4 | 18.9 | 4 / 6 / 11 | 26 / 49 | 47 | 3.4 / 3.2 | 5 / 9 / 9 | 0.25 | 1.0 |
| Before: all, practised | 26/30 | 8.2 | 0.2 | 19.0 | 3 / 6 / 10 | 24 / 44 | 14 | 3.6 / 3.0 | 4 / 8 / 7 | 0.12 | 1.5 |
| Before: all, good | 31/32 | 5.9 | 0.2 | 19.0 | 4 / 6 / 9 | 23 / 45 | 13 | 3.1 / 3.1 | 4 / 8 / 7 | 0.14 | 1.2 |

Life lost at each place in % of the full life, and falls a run in brackets:

| Place | new, before | new | practised, before | practised | good |
| --- | --- | --- | --- | --- | --- |
| wild | 3 | 14 | 1 | 0 | 2 |
| road_a | 0 | 0 | 0 | 0 | 0 |
| road_b | 2 | 5 | 0 | 0 | 1 |
| court | 0 | 1 | 0 | 3 | 1 |
| choir_a | 5 | 55 (0.1) | 3 | 11 | 8 |
| choir_b | 17 | 44 | 5 | 14 | 2 |
| ossuary | - | 21 | - | 14 | 4 |
| bells | 2 | 11 | 0 | 1 | 2 |
| vesper | 126 (0.6) | 222 (0.1) | 98 (0.1) | 46 | 38 |
| bridge_b | 4 | 56 | 1 | 12 | 6 |
| bridge_a | 1 | 10 | 0 | 2 | 0 |
| rampart | - | 3 | 0 | 0 | 0 |
| garden | - | 4 | 0 | 0 | 0 |
| rift | 3 | 6 | 1 | 1 | 0 |
| hall | 3 | 23 | 0 | 4 | 2 |
| nyxara | 170 (2.7) | 235 (0.8) | 93 (0.1) | 47 | 30 |

### Outside the curve

- **The clock.** The practised player needs 9 minutes for chapter I, not 12-16, and 10 for chapter II: 19 in
  all, just below the lower end of what is wanted. It never hesitates, never looks for the way and reads
  nothing, so a person takes longer. More life for the enemies would not mend the rest: a plain one already
  takes as many strikes as it should. A longer chapter needs more to do.
- **Plain packs** fall in 4-5 s from the first wound to the last, not in 6-14: skills for groups reach all of
  them at once.
- **Blows of the bosses.** What the ground announces costs the practised player 20 % in the mean, but the
  Warden only 14-17 %: that is what the armour is for. Small shots, which nothing announces, cost 8-10 %.
- **Falls of the new player** in chapter I, 32 runs for each class: Warden 1.5, Stalker 2.2, Embercaller 3.5,
  Soulbinder 1.5. All lie within 1-4, but further apart than one fall. The eight runs of the table above are too
  few for this number. In chapter II 1.1, in the mean of eight runs each.
- **The first two packs** take 3 % of a new player's life and never kill one. The simulated newcomer knows the
  keys; who still has to find them gets hurt more.
- **Blows of plain enemies** cost all but the Warden 11-13 % in chapter I and up to 9 % in chapter II, not 4-9 %.
- **Flasks.** The practised player uses 11 % of them between two rests in chapter I and 5 % in chapter II,
  not 40-70 %; the new one 54 % and 47 %.
- **Something better to wear** turns up every forty seconds in chapter I and every hundred in chapter II, not
  every two to three minutes.
- **The merchant** brings three to four decisions a visit, not two or three.
- **Plain enemies of chapter II** take the practised player five to seven strikes, not 2-4; only the Warden
  needs about four.
- **Standing still** among three skeletons, an acolyte and a marksman ends after 5-9 s at every level, as it
  should; the Soulbinder lasts 8-10 s and at level 1 does not fall at all, because the spirit draws them off.
- **Skills, runes, talents and virtues.** Of the 196 parts, 169 make the fights at level 12 at least 3 % faster
  or cheaper, and by more than the error of the measurement: either against packs of the first chapter on the
  hero's own level (96 pairs of fights for each part) or against packs of the second four levels above (72
  pairs, what `worth` does now). With the numbers before the last change it was 153. None makes them more than
  35 % faster; the Soulbinder's `sacrifice` comes nearest with 33 %. The other 27, and why such fights do not
  show them:

  | What | Why |
  | --- | --- |
  | `hot_blood`, `frost_coat`, `stillness`, `soul_armour` | 7 % more damage, 10-12 % smaller wounds and 16 % more life are sure, but less than two fights differ from each other |
  | Reaping on `verdict`, `vault`, `lunge`, `ward` and `bulwark`, Cleansing on `vault` | life or a barrier at every use, and two or three uses in a fight |
  | `lunge`, `light_feet`, `parting_shot`, `at_your_heels`, `standing_guard`, Frost on `ashstep` | they lead out of a tight place; the simulated player who leans on them uses them whenever they are ready |
  | `Aegis`, `Thorns`, `EmberPath` on the Embercaller, `Aegis`, `Thorns`, `Unburnt` on the Soulbinder | they answer a heavy wound, a blow from close by, an evasion or a deadly blow, and these two are seldom touched |
  | Sundering on `storm` and `comet`, Frost on `fan` | they count for those who are still standing, and few are |
  | `earthshaker`, `Echo` on the Soulbinder | a wider ring needs more than five around; an echo is luck, one skill in three |
