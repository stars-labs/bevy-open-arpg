"""The music. Everything grows out of one figure, D-C#-F-E, above a bass that walks down from D to A.

The quiet pieces and the fight share key, pace and bass, bar by bar: the fight may be faded in over them at any time.
"""
from dsp import *
from listing import group, sound
from orchestra import Stage, drum, midi, strike, timpani

BEAT = 0.9  # seconds; a bar of the quiet pieces is 158,760 samples long
THEME = "D4:3 C#4:1 | F4:2 E4:2 , C4:3 B3:1 | E4:2 D4:1 C4:1 , Bb3:3 A3:1 | D4:2 C4:1 Bb3:1 , A3:2 D4:2 | C#4:3 -:1"
BIG = "bdrum_mp_1", "bdrum_f_1", "bdrum_ff_1", "bdrum_fff_1"
WAR = "EthnicLargeMallet_hit_mf_1", "EthnicLargeMallet_hit_f_1", "EthnicLargeMallet_hit_ff_1", "EthnicLargeMallet_hit_ff_2"
STICKS = "EthnicLargeSticks_hit_mp_1", "EthnicLargeSticks_hit_mf_1", "EthnicLargeSticks_hit_f_1", "EthnicLargeSticks_hit_fff_1"
HIDE = "HDrumL_Hit_v2_rr1_Sum", "HDrumL_Hit_v2_rr2_Sum", "HDrumL_Hit_v3_rr1_Sum", "HDrumL_Hit_v3_rr2_Sum"
LOW_TOM = "TomL_HitM_v2_rr1_Mid", "TomL_HitM_v3_rr1_Mid", "TomL_HitM_v4_rr1_Mid"
HIGH_TOM = "TomH_HitM_v2_rr1_Mid", "TomH_HitM_v3_rr1_Mid", "TomH_HitM_v4_rr1_Mid"
FIELD = "RopeSnare_low_ns_Main_vl1_rr2", "RopeSnare_low_ns_Main_vl2_rr1", "RopeSnare_low_ns_Main_vl3_rr1"
ANVIL = "Anvil_Hit1_v1_rr1_Mid", "Anvil_Hit1_v2_rr1_Mid", "Anvil_Hit1_v3_rr1_Mid"
CRASH = "cymbal_crash1_mf1", "cymbal_crash1_ff2"


def knell(stage, note, bar, force, beat=0.0):
    """A great bell, two recordings deep."""
    stage.put("bells", strike("tubes", midi(note), force), stage.at(bar, beat))
    stage.put("bells", low(tape(strike("tubes", midi(note), force * 0.9), 0.5), 1800), stage.at(bar, beat), 1)


def ground(stage, bar, force, who=("basses", "celli"), octave=True):
    """D, C, B flat, A: eight bars."""
    stage.line("basses", who[0], "D2:8 , C2:8 , Bb1:8 , A1:8", bar, force)
    if octave:
        stage.line("celli", who[1], "A2:8 , A2:8 , G2:8 , A2:4 G2:4", bar, force)


def finish(x, amount=1.6, light=4.5):
    """Holds the whole together a little, as a hand on the fader would, and lets in some air: the players were recorded dark."""
    return around(x * db(-20 - loudness(x)), lambda y: shelf(compress(y, -20, amount, 0.03, 0.35), 1800, light))


group("Music")


@sound("music_menu", 1, -24, turns=True)
def music_menu(n):
    """The theme alone, then with everybody, then only sung."""
    s = Stage(24 * 4 * BEAT, BEAT, seed=11)
    # the lone cello over the walking bass
    ground(s, 0, [(0, 0.3), (6, 0.42), (8, 0.4)])
    s.line("violas", "violas", "F3:8 , E3:8 , D3:8 , E3:8", 0, [(0, 0.15), (3, 0.32), (8, 0.36)])
    s.line("cello", "cello", THEME, 0, [(0, 0.42), (1.2, 0.64), (2, 0.5), (3.1, 0.62), (4, 0.48), (5.1, 0.62), (6.6, 0.56), (7.8, 0.32)])
    for bar, notes in enumerate(("D2 A2 D3 F3 A3 D4", "D2 A2 F3 A3", "C2 A2 E3 A3 C4 E4", "C2 G2 E3 A3", "Bb1 D3 G3 Bb3 D4 G4", "Bb1 D3 G3 Bb3", "A1 E3 A3 D4 E4 A4", "A1 E3 G3 C#4")):
        s.short("harp", "harp", "/2 " + notes, bar, 0.4 if bar % 2 else 0.5)
    knell(s, "D4", 0, 0.42)
    s.sing("-:16 D3:8 , E3:4 C#3:4", 0, [(3.5, 0.15), (6, 0.35), (8, 0.35)], 6, "m")
    # everybody
    s.line("basses", "basses", "D2:8 , C2:8 , Bb1:8 , A1:4 , A1:4", 8, [(8, 0.5), (13, 0.8), (15, 0.85), (16, 0.5)])
    s.line("celli", "celli", "D3:4 A2:4 , C3:4 A2:4 , Bb2:4 D3:4 , A2:4 G2:4", 8, [(8, 0.5), (13, 0.8), (15, 0.8), (16, 0.45)])
    s.line("violas", "violas", "A3:4 F3:4 , A3:4 E3:4 , G3:4 Bb3:4 , A3:4 G3:4", 8, [(8, 0.45), (13, 0.75), (15, 0.8), (16, 0.4)])
    s.line("violins", "violins", "D5:3 C#5:1 | F5:2 E5:2 , C5:3 B4:1 | E5:2 D5:1 C5:1 , Bb4:2 D5:1 G5:1 | F5:2 E5:1 D5:1 , E5:2 D5:2 | C#5:4", 8, [(8, 0.45), (9.2, 0.62), (11, 0.6), (12.8, 0.9), (14, 0.88), (15.2, 0.8), (16, 0.35)])
    s.line("violins", "violins", "D4:3 C#4:1 | F4:2 E4:2 , C4:3 B3:1 | E4:2 D4:1 C4:1 , Bb3:2 D4:1 G4:1 | F4:2 E4:1 D4:1 , E4:2 D4:2 | C#4:4", 8, [(8, 0.4), (12.8, 0.8), (15.2, 0.75), (16, 0.35)], -2)
    s.line("horns", "horns", "A3:4 D4:4 , C4:4 A3:4 , D4:4 G4:2 F4:2 , E4:2 D4:2 C#4:3 -:1", 8, [(8, 0.3), (12.5, 0.75), (14.5, 0.8), (16, 0.4)])
    s.line("brass", "trombones", "-:16 G2:4 D3:4 , E3:4 A2:3 -:1", 8, [(12, 0.35), (14, 0.7), (16, 0.35)])
    s.line("brass", "tuba", "-:16 Bb1:8 , A1:7 -:1", 8, [(12, 0.35), (14, 0.65), (16, 0.35)])
    for text, who, vowels in (("-:16 D5:4 G5:2 F5:2 , E5:2 D5:2 C#5:4", "f", "ao"), ("-:16 Bb4:4 D5:2 D5:2 , A4:4 A4:4", "f", "ao"), ("-:16 G3:4 Bb3:4 , A3:4 E3:4", "m", "ao"), ("-:16 G2:4 D3:4 , A2:8", "m", "ao")):
        s.sing(text, 8, [(12, 0.35), (13.8, 0.8), (15.2, 0.75), (16, 0.35)], 7, who, vowels, gain=-2)
    s.put("timpani", timpani(50, 0.55), s.at(8))
    s.put("timpani", timpani(45, 0.7, 1, 3.4), s.at(14) - 3.4)
    s.put("timpani", timpani(45, 0.8, 2), s.at(14))
    s.put("drums", drum(BIG, 0.7), s.at(14))
    s.swell("susCymb1_cresc_7.5s", 14, 0.6)
    # and what is left: voices, a bell, the bass
    ground(s, 16, [(16, 0.42), (20, 0.34), (24, 0.28)])
    s.sing("D5:2 C#5:2 F5:2 E5:2 , C5:2 B4:2 E5:2 D5:2 , Bb4:2 A4:2 D5:2 C5:2 , A4:8", 16, [(16, 0.4), (17.2, 0.55), (20, 0.45), (22, 0.35), (24, 0.2)], 8, "f", "ou")
    s.sing("A3:4 D4:4 , C4:4 A3:4 , G3:4 G3:4 , E3:4 E3:4", 16, [(16, 0.38), (17.2, 0.5), (20, 0.42), (24, 0.2)], 6, "m", "ou", gain=-1)
    s.sing("F3:8 , E3:8 , D3:8 , A2:4 C#3:4", 16, [(16, 0.36), (20, 0.4), (24, 0.2)], 6, "m", "ou", gain=-1)
    for k, note in enumerate("D4 C#4 F4 E4 C4 B3 E4 D4".split()):
        s.put("bells", strike("chimes", midi(note), 0.4 - 0.012 * k), s.at(16, 2 * k))
    knell(s, "D4", 20, 0.4)
    s.short("harp", "harp", "/1 Bb1 . D3 . G3 . . . A1 . E3 . A3", 20, 0.4)
    return finish(s.mix("nave", -4))


@sound("music_reliquary", 1, -26, turns=True)
def music_reliquary(n):
    """Chapter one. Four times over the same bass: a bell and a harp, a cello, the dead who sing, ashes."""
    s = Stage(32 * 4 * BEAT, BEAT, seed=12)
    # 1: hardly anything
    ground(s, 0, [(0, 0.32), (4, 0.38), (8, 0.36)])
    knell(s, "D4", 0, 0.46)
    knell(s, "D4", 4, 0.36)
    for bar, notes in ((0, "D2 . A2 . F3"), (1, ". . . A4"), (2, "C2 . A2 . E3"), (3, ". . . . . C4 E4"), (4, "Bb1 . G2 . D3"), (5, ". . . G4 . D4"), (6, "A1 . E3 . A3"), (7, ". . D4 . C#4")):
        s.short("harp", "harp", "/2 " + notes, bar, 0.45)
    s.sing("-:16 D3:8 , D3:4 C#3:4", 0, [(3.5, 0.12), (6, 0.36), (8, 0.3)], 6, "m")
    s.sing("-:16 Bb2:8 , A2:8", 0, [(3.5, 0.12), (6, 0.36), (8, 0.3)], 6, "m")
    s.line("violins", "violins_trem", "-:8 A4:8 , G4:8 , A4:8", 0, [(2, 0.03), (5, 0.17), (8, 0.1)])
    # 2: the cello tells it
    ground(s, 8, 0.36)
    s.line("violas", "violas", "F3:8 , E3:8 , D3:8 , E3:8", 8, [(8, 0.25), (12, 0.38), (16, 0.35)])
    s.line("violas", "violas", "A3:8 , A3:4 G3:4 , G3:8 , A3:4 G3:4", 8, [(8, 0.2), (12, 0.35), (16, 0.33)])
    s.line("cello", "cello", THEME, 8, [(8, 0.42), (9.2, 0.66), (10, 0.5), (11.1, 0.62), (12, 0.48), (13.1, 0.6), (14.6, 0.55), (15.8, 0.3)])
    for bar, notes in enumerate(("D2 . . A2", "D3 . . F3", "C2 . . A2", "C3 . . E3", "Bb1 . . G2", "Bb2 . . D3", "A1 . . E3", "A2 . G3")):
        s.short("harp", "harp", "/1 " + notes, 8 + bar, 0.36)
    # 3: the figure in long notes for the choir, the cello climbs around it
    ground(s, 16, [(16, 0.42), (21, 0.62), (23, 0.6), (24, 0.35)])
    s.sing("D5:2 C#5:2 F5:2 E5:2 , C5:2 B4:2 E5:2 D5:2 , Bb4:2 A4:2 D5:2 C5:2 , A4:4 D5:2 C#5:2", 16, [(16, 0.34), (18, 0.45), (21.5, 0.66), (23, 0.6), (24, 0.25)], 8, "f", "ou")
    s.sing("F4:4 A4:4 , E4:4 G4:4 , D4:4 G4:4 , E4:4 E4:4", 16, [(16, 0.3), (21.5, 0.6), (23, 0.55), (24, 0.25)], 6, "mf", "ou", gain=-2)
    s.sing("A3:8 , A3:8 , G3:8 , G3:4 A3:4", 16, [(16, 0.3), (21.5, 0.6), (23, 0.55), (24, 0.25)], 6, "m", "ou", gain=-2)
    s.sing("D3:8 , C3:8 , Bb2:8 , A2:8", 16, [(16, 0.3), (21.5, 0.6), (23, 0.55), (24, 0.25)], 6, "m", "ou", gain=-2)
    s.line("cello", "cello", "A3:1 D4 F4 A4 | G#4:1 A4:3 , G4:1 E4 C4 E4 | D4:1 E4:3 , F4:1 D4 Bb3 D4 | G4:2 F4:1 E4:1 , E4:2 A3:2 | D4:2 C#4:1 -:1", 16, [(16, 0.42), (17, 0.58), (19, 0.52), (21, 0.7), (22.5, 0.62), (24, 0.3)])
    s.line("violins", "violins", "-:16 D5:4 G5:4 , E5:4 D5:2 C#5:2", 16, [(20, 0.15), (21.8, 0.5), (23, 0.45), (24, 0.15)])
    s.line("violas", "violas", "F3:8 , E3:8 , G3:8 , A3:4 G3:4", 16, [(16, 0.3), (21.5, 0.58), (24, 0.25)])
    s.line("horns", "horns", "-:8 C4:4 E4:4 , D4:4 G4:4 , E4:4 D4:2 C#4:1 -:1", 16, [(18, 0.2), (21.6, 0.52), (23, 0.5), (24, 0.2)])
    s.put("timpani", timpani(50, 0.4), s.at(16))
    s.put("timpani", timpani(45, 0.42, 1, 3.4), s.at(22) - 3.4)
    s.put("timpani", timpani(45, 0.5, 2), s.at(22))
    s.swell("susCymb2_cresc_7s", 22, 0.4)
    # 4: it comes apart
    ground(s, 24, [(24, 0.34), (28, 0.3), (32, 0.24)])
    for k, note in enumerate("D4 C#4 F4 E4 C4 B3 E4 D4 Bb3 A3 D4 C4 A3".split()):
        s.put("bells", strike("chimes", midi(note), 0.42 - 0.01 * k), s.at(24, 2 * k + 0.5))
    s.sing("A3:8 , A3:8 , G3:8 , E3:8", 24, [(24, 0.3), (27, 0.36), (32, 0.12)], 5, "m")
    s.sing("D3:8 , C3:8 , D3:8 , A2:8", 24, [(24, 0.3), (27, 0.36), (32, 0.12)], 5, "m")
    s.line("celli", "celli_trem", "D3:8 , E3:8 , D3:8 , C#3:8", 24, [(24, 0.1), (28, 0.26), (32, 0.1)])
    s.line("cello", "cello", "-:16 G3:2 A3:1 Bb3:1 | D4:3 C#4:1 , A3:6 -:2", 24, [(28, 0.4), (29.2, 0.55), (30, 0.42), (31.5, 0.15)])
    knell(s, "D4", 28, 0.32)
    s.short("harp", "harp", "/1 D2 . . . . . . . C2 . . . . . . . Bb1 . D3 . . . . . A1 . E3 . A3", 24, 0.36)
    return finish(s.mix("nave", -3))


FIGURE = ("D3! D2 D2 C#3! D2 D2 F3! E3", "C3! C2 C2 B2! C2 C2 E3! D3", "Bb2! G2 G2 A2! G2 G2 D3! C3", "A2! A2 A2 C#3! A2 A2 E3! G3")


@sound("music_fight", 1, -23, turns=True)
def music_fight(n):
    """The same bass at twice the pulse: hide, iron and thrown bows. Runs together with a quiet piece."""
    s = Stage(24 * 4 * BEAT, BEAT, seed=13)
    roots = "D2", "C2", "Bb1", "A1"
    for turn in range(3):
        first = 8 * turn
        for k, figure in enumerate(FIGURE):
            for half in range(4):  # four times two beats on every bass note
                bar = first + 2 * k + half / 2
                push = 0.6 + 0.07 * turn + 0.03 * half
                s.short("celli", "celli_short", "/4 " + figure, bar, push, gain=1)
                s.short("basses", "basses_short", f"/4 {roots[k]}! . . {roots[k]} . . {roots[k]}! .", bar, push, gain=2)
                if turn:
                    up = " ".join(w[:-1] + str(int(w[-1]) + 1) if w[-1] != "!" else w[:-2] + str(int(w[-2]) + 1) + "!" for w in figure.split())
                    s.short("violas", "violas_short", "/4 " + up, bar, push - 0.1, gain=-1)
        # the skins
        phrase = ("X..x..X. X..x.xX.", "X..x..X. X.xx.xXo")
        for k in range(8):
            bar, hard = first + k, 0.72 + 0.06 * turn
            s.drums(WAR, phrase[k % 2], bar, 4, hard, 0.92)
            s.drums(BIG, "X....... X.......", bar, 4, hard - 0.05, gain=-1)
            s.drums(STICKS, "o.oxo.ox o.oxoxox" if turn else "....x... ....x.o.", bar, 4, hard - 0.2, 1.05, gain=-2)
            s.drums(FIELD, "....X... ....X..o" if k % 4 < 3 else "....X... ..xxXxxX", bar, 4, hard - 0.04, 0.9)
            if turn == 2:
                s.drums(LOW_TOM, "...x..x. ...x.xx.", bar, 4, hard - 0.12, gain=-3)
        for k in (0, 4):
            s.drums(ANVIL, "X", first + k, 1, 0.62, 0.72, "metal", 1)
        s.drums(HIGH_TOM, "xxxx", first + 7.75, 4, 0.7, gain=-2)
        s.drums(LOW_TOM, "xXxX", first + 7.75, 4, 0.8, 0.95, gain=-2)
        s.swell(("susCymb1_cresc_2s", "susCymb1_cresc_4s", "susCymb2_cresc_4s")[turn], first + 8, 0.55 + 0.05 * turn)
        s.put("metal", drum(CRASH, 0.5 + 0.1 * turn, 0.8), s.at(first))
    # low brass: the figure in long notes
    for first, force in ((8, 0.62), (16, 0.75)):
        rise = [(first, force - 0.15), (first + 6, force), (first + 7.5, force + 0.1), (first + 8, force - 0.2)]
        s.line("brass", "trombones", "D3:2 , C#3:2 , F3:2 , E3:2 , C3:2 , B2:2 , E3:2 , D3:2 , Bb2:2 , A2:2 , D3:2 , C3:2 , A2:4 , C#3:2 , E3:2", first, rise)
        s.line("brass", "tuba", "D2:2 , D2:2 , D2:2 , D2:2 , C2:2 , C2:2 , C2:2 , C2:2 , Bb1:2 , Bb1:2 , Bb1:2 , Bb1:2 , A1:4 , A1:4", first, rise, -1)
        for k, root in enumerate((50, 48, 46, 45)):
            for half in range(4):
                s.put("timpani", timpani(root, force - 0.05 + 0.03 * half, half), s.at(first + 2 * k, 2 * half))
        s.put("timpani", timpani(45, force + 0.05, 5, 1.7), s.at(first + 8) - 1.75)
    # and at last the theme, high above
    s.line("horns", "horns", THEME, 16, [(16, 0.68), (21, 0.8), (24, 0.6)], 1)
    s.line("violins", "violins_trem", "D5:8 , C5:8 , Bb4:8 , A4:4 C#5:4", 16, [(16, 0.4), (23.5, 0.72), (24, 0.5)], 1)
    return finish(s.mix("hall", -3), 1.8, 6)


@sound("music_bastion", 1, -26, turns=True)
def music_bastion(n):
    """Chapter two. The same way down, but cold: bells under water, women's voices in bare fifths, the moon."""
    s = Stage(32 * 4 * BEAT, BEAT, seed=14)
    # 1: bells
    ground(s, 0, [(0, 0.3), (8, 0.34)], octave=False)
    for bar, notes in ((0, "D4 C#4 F4 E4"), (4, "Bb3 A3 D4 C4")):
        for k, note in enumerate(notes.split()):
            knell(s, note, bar, 0.52 - 0.03 * k, 2 * k)
    s.line("bells", "bowed_bars", "-:4 A4:8 , G4:8 , D5:6 , A4:6", 0, [(1, 0.1), (3, 0.34), (8, 0.26)])
    s.line("violins", "violins_trem", "A4:8 , E5:8 , D5:8 , A4:8", 0, [(0, 0.04), (3, 0.16), (8, 0.14)])
    s.put("metal", drum("susCymb1_bow_13", 0.35, 0.7), s.at(2))
    s.put("metal", drum("susCymb2_bowed_4", 0.32, 0.6), s.at(6))
    # 2: women, a fifth apart, without warmth
    ground(s, 8, [(8, 0.3), (14, 0.38), (16, 0.36)], octave=False)
    upper = "A4:3 G#4:1 | A4:2 C5:2 , G4:3 F#4:1 | G4:2 B4:2 , F4:3 E4:1 | F4:2 A4:2 , E4:2 A4:2 | G4:2 E4:2"
    lower = "D4:3 C#4:1 | D4:2 F4:2 , C4:3 B3:1 | C4:2 E4:2 , Bb3:3 A3:1 | Bb3:2 D4:2 , A3:2 D4:2 | C#4:4"
    s.sing(upper, 8, [(8, 0.34), (9.5, 0.5), (12, 0.42), (13.5, 0.54), (16, 0.3)], 5, "f", "ou")
    s.sing(lower, 8, [(8, 0.32), (9.5, 0.48), (12, 0.4), (13.5, 0.52), (16, 0.3)], 5, "f", "ou")
    for bar, notes in ((8, ". . D6 . . A5"), (9, ". . . . C6"), (10, ". E5 . . . B5"), (11, ". . . G5"), (12, ". . Bb5 . . D5"), (13, ". . . . A5"), (14, ". E5 . . A5"), (15, ". . C#5 . G5")):
        s.short("harp", "harp", "/2 " + notes, bar, 0.38)
    knell(s, "D4", 8, 0.36)
    knell(s, "Bb3", 12, 0.34)
    s.line("bells", "bowed_bars", "D5:8 , E5:8 , D5:8 , A4:7", 8, [(8, 0.12), (12, 0.28), (16, 0.2)])
    # 3: the drowned join in
    ground(s, 16, [(16, 0.4), (22, 0.6), (24, 0.34)])
    s.sing("D3:4 F3:2 E3:2 , C3:4 E3:2 D3:2 , Bb2:4 D3:2 C3:2 , A2:4 C#3:4", 16, [(16, 0.36), (22, 0.64), (24, 0.28)], 8, "m", "ou")
    s.sing("A3:8 , G3:4 A3:4 , G3:4 Bb3:4 , A3:4 G3:4", 16, [(16, 0.3), (22, 0.6), (24, 0.26)], 6, "m", "ou", gain=-2)
    s.sing(upper, 16, [(16, 0.36), (21.5, 0.64), (23, 0.6), (24, 0.26)], 6, "f", "oa")
    s.line("violas", "violas", "F3:6 E3:2 , E3:8 , D3:4 G3:4 , A3:4 G3:4", 16, [(16, 0.28), (22, 0.56), (24, 0.24)])
    s.line("violins", "violins", "-:8 E4:4 G4:4 , D4:4 G4:4 , E4:4 C#4:4", 16, [(18, 0.15), (22, 0.5), (24, 0.2)])
    s.line("organ", "organ_soft", "D3:8 , C3:8 , Bb2:8 , A2:8", 16, [(16, 0.2), (22, 0.5), (24, 0.2)])
    s.line("organ", "organ_soft", "A3:8 , A3:8 , G3:8 , E3:8", 16, [(16, 0.2), (22, 0.46), (24, 0.2)])
    for k in range(4):
        knell(s, ("D4", "C4", "Bb3", "A3")[k], 16 + 2 * k, 0.4 + 0.05 * k)
    s.put("timpani", timpani(45, 0.42, 1, 3.4), s.at(22) - 3.4)
    s.put("timpani", timpani(45, 0.52, 2), s.at(22))
    s.swell("susCymb1_cresc_7.5s", 22, 0.42)
    # 4: one voice is left
    ground(s, 24, [(24, 0.32), (32, 0.22)], octave=False)
    s.sing("D5:3 C#5:1 | F5:2 E5:2 , C5:3 B4:1 | E5:2 D5:1 C5:1 , Bb4:3 A4:1 | D5:2 C5:2 , A4:7 -:1", 24, [(24, 0.36), (25.2, 0.52), (27, 0.46), (29.2, 0.5), (31, 0.36), (32, 0.12)], 1, "f8", "ou", "voice", 1)
    s.line("bells", "bowed_bars", "A4:8 , A4:8 , G4:8 , E5:7", 24, [(24, 0.2), (28, 0.28), (32, 0.12)])
    s.line("celli", "celli_trem", "A3:8 , A3:8 , G3:8 , E3:8", 24, [(24, 0.08), (28, 0.22), (32, 0.08)])
    for bar, notes in ((25, ". . . A5"), (27, ". . G5 . . E5"), (29, ". . . D5 . Bb5"), (31, ". A5 . . . E5")):
        s.short("harp", "harp", "/2 " + notes, bar, 0.36)
    knell(s, "D4", 24, 0.36)
    knell(s, "A3", 30, 0.34)
    return finish(s.mix("nave", -1))


CHORDS = ("D3 A3 D4 F4", "C#3 A3 E4 A4", "F3 A3 C4 F4", "E3 G3 C4 E4", "G3 Bb3 D4 G4", "F#3 A3 D4 A4", "Bb2 Bb3 D4 F4", "A2 A3 C#4 E4")


@sound("music_boss", 1, -20, turns=True)
def music_boss(n):
    """The ember king. A driven bass, and the figure in brass, every note of it a chord."""
    s = Stage(56 * 4 * 0.4, 0.4, seed=15)
    low_, high_ = "D2! D2 D2 Eb2! D2 D2 F2! E2", "D2! D2 D2 F2! D2 D2 Ab2! G2"
    bass = "D2", "C#2", "F1", "E1", "G1", "F#1", "Bb1", "A1"

    def drive_(bar, root, push, figure=None):
        """One bar of thrown bows on a bass note."""
        m = midi(root)
        names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
        note = lambda q: names[q % 12] + str(q // 12 - 1)
        m = m if m >= 36 else m + 12
        third = 4 if root in ("F1", "E1", "Bb1", "A1") else 3
        steps = figure or " ".join((note(m) + "!", note(m), note(m), note(m + 7) + "!", note(m), note(m), note(m + 12) + "!", note(m + third)))
        s.short("celli", "celli_short", "/2 " + steps, bar, push, gain=3)
        s.short("basses", "basses_short", f"/2 {root}! . . {root} . . {root}! .", bar, push, gain=4)

    def skins(bar, bars, hard, busy):
        for k in range(bars):
            s.drums(WAR, ("X..x..X.", "X..x.xX.", "X..x..X.", "X.xx.xXx")[k % 4], bar + k, 2, hard, 0.9)
            s.drums(BIG, "X...X...", bar + k, 2, hard - 0.08, gain=-2)
            s.drums(FIELD, ("....X...", "....X.x.", "....X...", "....XxXX")[k % 4], bar + k, 2, hard - 0.02, 0.88)
            if busy:
                s.drums(STICKS, "oxoxXxoxoxoxXxox", bar + k, 4, hard - 0.22, 1.05, gain=-3)
                s.drums(LOW_TOM, "..x..x..x..x..xx" if k % 2 else "...x..x....x..x.", bar + k, 4, hard - 0.14, gain=-4)

    # A: it comes nearer
    for k in range(8):
        drive_(k, "D2", 0.58 + 0.03 * k, (low_, low_, low_, high_)[k % 4])
    skins(0, 4, 0.66, False)
    skins(4, 4, 0.76, True)
    s.line("brass", "trombones", "-:12 D3:1 Eb3:3 , -:12 D3:1 F3:3", 0, [(0, 0.6), (8, 0.8)])
    s.line("brass", "tuba", "-:12 D2:4 , -:12 D2:4", 0, [(0, 0.6), (8, 0.8)])
    s.drums(ANVIL, "X", 0, 1, 0.7, 0.7, "metal", 2)
    s.drums(ANVIL, "X", 4, 1, 0.7, 0.7, "metal", 2)
    s.swell("susCymb1_cresc_2s", 8, 0.7)
    # B and D: the figure
    for first, force, full in ((8, 0.68, False), (16, 0.75, False), (32, 0.79, True), (40, 0.86, True)):
        shape_ = [(first, force - 0.08), (first + 7, force + 0.05), (first + 8, force - 0.05)]
        tops = " , ".join(f"{c.split()[3]}:4" for c in CHORDS)
        for k in range(8):
            drive_(first + k, bass[k], force - 0.08)
            s.put("timpani", timpani((50, 49, 53, 52, 43, 42, 46, 45)[k], force - 0.05, k), s.at(first + k))
        held = [(q, v - 0.1 * full) for q, v in shape_]  # where the short notes strike, the long ones step back
        s.line("horns", "horns", "D4:4 , C#4:4 , F4:4 , E4:4 , G4:4 , F#4:4 , Bb4:4 , A4:4" if first == 40 else "D4:4 , C#4:4 , F4:4 , E4:4 , G4:4 , F#4:4 , D4:4 , E4:4", first, held, 2)
        s.line("brass", "trombones", "D3:4 , C#3:4 , F3:4 , E3:4 , G3:4 , F#3:4 , Bb3:4 , A3:4", first, held, 1)
        s.line("brass", "trombones", "A2:4 , A2:4 , A2:4 , G2:4 , Bb2:4 , A2:4 , D3:4 , C#3:4", first, held, -1)
        s.line("brass", "tuba", "D2:4 , C#2:4 , F1:4 , E1:4 , G1:4 , F#1:4 , Bb1:4 , A1:4", first, held)
        if first > 8:  # the burnt sing
            for q, sex in ((1, "m"), (2, "m"), (3, "mf")):
                s.sing(" , ".join(f"{c.split()[q]}:4" for c in CHORDS), first, shape_, 7, sex, "ae", gain=-2.5, slide=0.05)
        if full:
            s.sing(" , ".join(f"{c.split()[0]}:4" for c in CHORDS), first, shape_, 6, "m", "ae", gain=-3.5, slide=0.05)
            for k, c in enumerate(CHORDS):
                root, a, b, d = c.split()
                last = "." if k % 2 == 0 else f"{root}+{a}"
                s.short("brass", "trombones_short", f"/2 {root}+{a}! . . {root}+{a} . . {root}+{a}! {last}", first + k, force + 0.04, gain=2)
                s.short("horns", "horns_short", f"/2 {b}+{d}! . . {b}+{d} . . {b}+{d}! .", first + k, force, gain=2)
                lift = lambda w: w[:-1] + str(int(w[-1]) + 1)
                s.short("violins", "violins_short", f"/4 {lift(d)}! {lift(b)} {lift(a)} {lift(b)} {lift(d)} {lift(b)} {lift(a)} {lift(b)} {lift(d)}! {lift(b)} {lift(a)} {lift(b)} {lift(d)}! {lift(b)} {lift(d)} {lift(b)}", first + k, force - 0.15)
                s.short("violas", "violas_short", f"/4 {d}! {b} {a} {b} {d} {b} {a} {b} {d}! {b} {a} {b} {d}! {b} {d} {b}", first + k, force - 0.12)
        else:
            s.line("violas", "violas_trem", tops, first, [(first, force - 0.3), (first + 8, force - 0.1)])
        skins(first, 8, force, full or first == 16)
        s.put("metal", drum(CRASH, force, 0.8), s.at(first))
        s.drums(ANVIL, "X", first + 4, 1, force - 0.1, 0.7, "metal", 1)
        s.swell("susCymb1_cresc_2s", first + 8, force - 0.1)
    # C: the fire breathes in
    s.put("drums", drum("gong_f", 0.75, 0.7), s.at(24), -1)
    s.drums(HIDE, "X..x............ X..x............ X..x............ X..x........x...", 24, 2, 0.74, 0.62)
    s.line("basses", "basses", "D2:16 , D2:16", 24, [(24, 0.65), (28, 0.55), (32, 0.75)])
    s.line("violas", "violas_trem", "D4:8 Eb4:4 E4:4 , D4:8 F4:4 E4:4", 24, [(24, 0.2), (28, 0.4), (32, 0.75)])
    s.line("celli", "celli_trem", "A3:8 A3:8 , Bb3:8 G#3:8", 24, [(24, 0.2), (28, 0.4), (32, 0.75)])
    s.sing("D3:4 C#3:4 F3:4 E3:4 , D3:4 C#3:4 F3:4 E3:4", 24, [(24, 0.56), (28, 0.6), (32, 0.74)], 9, "m", "ou")
    s.sing("-:16 D4:4 C#4:4 F4:4 E4:4", 24, [(28, 0.4), (32, 0.75)], 7, "mf", "oa")
    s.put("timpani", timpani(50, 0.85, 1, 3.0), s.at(32) - 3.05)
    s.drums(LOW_TOM, "xxxxxxxxXxXxXXXX", 31, 4, [(31, 0.4), (32, 0.9)], gain=-2)
    s.swell("susCymb2_cresc_4s", 32, 0.75)
    # E: hammers
    for k in range(8):
        drive_(48 + k, "D2", 0.8, (low_, high_)[k % 2])
        s.short("brass", "trombones_short", "/2 D3! . . D3 . Eb3! . . " if k % 2 == 0 else "/2 D3! . . F3 . Ab3! G3! .", 48 + k, 0.85, gain=2)
        s.short("brass", "tuba_short", "/2 D2! . . D2 . Eb2! . ." if k % 2 == 0 else "/2 D2! . . F2 . Ab2! G2! .", 48 + k, 0.85, gain=1)
        s.short("horns", "horns_short", "/2 A3! . . A3 . Bb3! . ." if k % 2 == 0 else "/2 A3! . . C4 . D4! D4! .", 48 + k, 0.85, gain=1)
        s.put("timpani", timpani(50, 0.75, k), s.at(48 + k))
    skins(48, 7, 0.88, True)
    s.drums(WAR, "X.X.X.X.XXXXXXXX", 55, 4, 0.9, 0.9)
    s.drums(HIGH_TOM, "x.x.x.x.xxxxxxxx", 55, 4, 0.8, gain=-2)
    s.drums(ANVIL, "X...X...", 52, 1, 0.75, 0.7, "metal", 2)
    s.swell("susCymb1_cresc_1.5s", 56, 0.7)
    return finish(s.mix("hall", -4), 2.0)


@sound("music_boss_2", 1, -20, turns=True)
def music_boss_2(n):
    """The queen below the moon: a dance in three, an organ under water, bells, and women who do not breathe."""
    s = Stage(64 * 3 * 0.45, 0.45, bar=3, seed=16)
    # C, B, B flat, A, A flat, F, G, G: two bars each
    bass = "C2", "B1", "Bb1", "A1", "Ab1", "F1", "G1", "G1"
    broken = ("C3! G3 Eb3 G3 C4 G3", "B2! G3 D3 G3 B3 G3", "Bb2! G3 Eb3 G3 C4 G3", "A2! F3 C3 F3 A3 F3", "Ab2! Eb3 C3 Eb3 Ab3 Eb3", "F2! C3 Ab2 C3 F3 C3", "G2! D3 C3 D3 G3 D3", "G2! D3 B2 D3 G3 D3")
    theme = "C5:3 B4:3 , Eb5:3 D5:3 , C5:3 Bb4:2 C5:1 , Eb5:3 C5:3 , Ab4:3 C5:3 , F5:3 Eb5:2 D5:1 , D5:6 , B4:6"
    alto = "G4:6 , G4:6 , G4:6 , F4:6 , Eb4:6 , Ab4:6 , G4:6 , G4:6"
    tenor = "Eb4:6 , D4:6 , Eb4:6 , C4:6 , C4:6 , C4:6 , C4:6 , D4:6"
    deep = "C3:6 , B2:6 , Bb2:6 , A2:6 , Ab2:6 , F3:6 , G3:6 , G3:6"

    def dance(first, force, strings, skins, bars=16):
        for k in range(bars // 2):
            for half in range(2):
                bar = first + 2 * k + half
                s.short("celli", "celli_short", "/2 " + broken[k], bar, force)
                if strings:
                    up = " ".join(w.replace("!", "")[:-1] + str(int(w.replace("!", "")[-1]) + 1) + ("!" if "!" in w else "") for w in broken[k].split())
                    s.short("violas", "violas_short", "/2 " + up, bar, force - 0.08)
                s.short("basses", "basses_short" if skins else "basses_pluck", f"/1 {bass[k]}! . .", bar, force, gain=2)
                if skins:
                    root = midi(bass[k]) + 12
                    s.put("timpani", timpani(root, force + 0.04, half), s.at(bar))
                    s.drums(WAR, "X..x.." if half == 0 else "X..xxx", bar, 2, force, 0.95, gain=1)
                    s.drums(HIDE, "..x..x", bar, 2, force - 0.15, 0.8, gain=-1)

    def organ(first, force, full):
        who = "organ" if full else "organ_soft"
        for text in (alto, tenor):
            s.line("organ", who, text, first, force, -3)
        s.line("organ", "organ_pedal", "C2:6 , B1:6 , Bb1:6 , A1:6 , Ab1:6 , F1:6 , G1:6 , G1:6", first, force, -1)

    # I
    dance(0, 0.62, False, False, 8)
    for k in range(4, 8):
        for half in range(2):
            s.short("celli", "celli_short", "/2 " + broken[k], 2 * k + half, 0.66)
            s.short("basses", "basses_short", f"/1 {bass[k]}! . .", 2 * k + half, 0.66, gain=2)
            s.put("timpani", timpani(midi(bass[k]) + 12, 0.6 + 0.02 * k, half), s.at(2 * k + half))
            s.drums(HIDE, "X..x.x", 2 * k + half, 2, 0.6, 0.75, gain=-1)
    organ(0, [(0, 0.35), (16, 0.55)], False)
    for bar, note in ((0, "C4"), (4, "G4"), (8, "C4"), (12, "G4")):
        knell(s, note, bar, 0.6)
    s.sing("-:24 C5:6 , Eb5:3 D5:3 , C5:6 , B4:6", 0, [(8, 0.3), (15, 0.6), (16, 0.4)], 6, "f", "ou")
    s.swell("susCymb1_cresc_2s", 16, 0.6)
    # II
    dance(16, 0.74, True, True)
    organ(16, [(16, 0.6), (31, 0.72)], True)
    s.sing(theme, 16, [(16, 0.62), (28, 0.8), (32, 0.6)], 9, "f", "ao", gain=1)
    s.sing(alto, 16, [(16, 0.55), (28, 0.74), (32, 0.55)], 7, "f", "ao", gain=-1)
    s.line("horns", "horns", "C4:6 , D4:6 , Eb4:6 , F4:6 , Eb4:6 , F4:6 , G4:6 , F4:3 D4:3", 16, [(16, 0.5), (30, 0.72), (32, 0.5)])
    s.put("metal", drum(CRASH, 0.75, 0.8), s.at(16))
    for bar in (16, 20, 24, 28):
        knell(s, "C4" if bar % 8 == 0 else "G4", bar, 0.62)
    # III: the water is still
    s.put("drums", drum("gong_mf", 0.62, 0.75), s.at(32), -3)
    for k in range(8):
        for half in range(2):
            s.short("basses", "basses_pluck", f"/1 {bass[k]}! . .", 32 + 2 * k + half, 0.55 + 0.02 * k, gain=1)
    s.short("harp", "harp", "/2 " + " ".join(f"{' '.join(w.rstrip('!') for w in b.split())} . . . . . ." for b in broken), 32, 0.5)
    s.sing(theme, 32, [(32, 0.5), (42, 0.6), (48, 0.62)], 1, "f5", "ou", "voice", 3)
    s.line("bells", "bowed_bars", "G5:6 , G5:6 , Eb5:6 , F5:6 , Eb5:6 , C5:6 , D5:6 , D5:6", 32, [(32, 0.3), (48, 0.5)])
    s.line("violins", "violins_trem", "-:24 Ab4:6 , C5:6 , D5:6 , D5:6", 32, [(40, 0.15), (48, 0.75)])
    s.line("violas", "violas_trem", "-:24 Eb4:6 , Ab4:6 , G4:6 , B4:6", 32, [(40, 0.15), (48, 0.75)])
    s.line("basses", "basses", "-:24 Ab1:6 , F1:6 , G1:6 , G1:6", 32, [(40, 0.2), (48, 0.7)])
    s.put("timpani", timpani(43, 0.85, 1, 4.0), s.at(48) - 4.05)
    s.swell("susCymb2_cresc_4s", 48, 0.8)
    knell(s, "C4", 32, 0.55)
    knell(s, "G4", 40, 0.5)
    # IV: the flood
    dance(48, 0.84, True, True)
    organ(48, [(48, 0.75), (63, 0.88)], True)
    s.sing(theme, 48, [(48, 0.8), (60, 0.95), (64, 0.75)], 10, "f", "ao", gain=2)
    s.sing(alto, 48, [(48, 0.7), (60, 0.88), (64, 0.7)], 7, "f", "ao", gain=-1)
    s.sing(tenor, 48, [(48, 0.7), (60, 0.88), (64, 0.7)], 7, "m", "ao", gain=-1)
    s.sing(deep, 48, [(48, 0.7), (60, 0.88), (64, 0.7)], 7, "m", "ao", gain=-1)
    s.line("violins", "violins", theme, 48, [(48, 0.7), (60, 0.9), (64, 0.7)], 1)
    s.line("horns", "horns", "C4:6 , D4:6 , Eb4:6 , F4:6 , Eb4:6 , F4:6 , G4:6 , G4:6", 48, [(48, 0.65), (62, 0.85), (64, 0.6)], 1)
    s.line("brass", "trombones", deep, 48, [(48, 0.6), (62, 0.82), (64, 0.6)])
    s.line("brass", "tuba", "C2:6 , B1:6 , Bb1:6 , A1:6 , Ab1:6 , F1:6 , G1:6 , G1:6", 48, [(48, 0.6), (62, 0.82), (64, 0.6)])
    s.put("metal", drum(CRASH, 0.9, 0.8), s.at(48))
    s.put("metal", drum(CRASH, 0.8, 0.8), s.at(56))
    for bar in range(48, 64, 2):
        knell(s, "C4" if bar % 4 == 0 else "G4", bar, 0.6)
    s.drums(LOW_TOM, "xxxxxxxxxXXX", 63, 4, [(63, 0.6), (64, 0.95)], gain=-1)
    return finish(s.mix("nave", -7), 1.9)


@sound("music_victory", 1, -19, most=1, gap=1.0)
def music_victory(n):
    """The figure finds its way out, into the light of D major."""
    s = Stage(9.0, 0.55, seed=17, tail=2.0)
    swell_ = [(0, 0.6), (1, 0.85), (1.6, 0.9), (3.0, 0.4)]
    for text, who, seat, gain in (("D5:1 C#5 F5 E5 F#5:7", "violins", "violins", 1), ("D4:1 C#4 F4 E4 F#4:7", "horns", "horns", 2), ("F4:1 E4 D4 G4 A4:7", "violas", "violas", 0), ("Bb3:2 C4:2 D4:7", "trombones", "brass", 0), ("F3:2 G3:2 A3:7", "trombones", "brass", 0), ("Bb2:2 C3:2 D3:7", "celli", "celli", 1), ("Bb1:2 C2:2 D2:7", "tuba", "brass", 0), ("Bb1:2 C2:2 D2:7", "basses", "basses", 1)):
        s.line(seat, who, text, 0, swell_, gain)
    for text, sex in (("D5:1 C#5 F5 E5 F#5:7", "f"), ("Bb4:2 C5:2 A4:7", "f"), ("F4:1 E4 D4 G4 D4:7", "m"), ("Bb2:2 C3:2 D3:7", "m")):
        s.sing(text, 0, swell_, 7, sex, "ao", gain=0, slide=0.05)
    s.put("timpani", timpani(46, 0.75), s.at(0))
    s.put("timpani", timpani(45, 0.8, 1, 1.0), s.at(1) - 1.02)
    s.put("timpani", timpani(50, 0.9), s.at(1))
    s.put("drums", drum(BIG, 0.8), s.at(1))
    s.put("metal", drum(CRASH, 0.8, 0.85), s.at(1))
    knell(s, "D4", 1, 0.75)
    s.short("harp", "harp", "/6 D3 F#3 A3 D4 F#4 A4 D5 F#5 A5 D6", 1, 0.55)
    x = s.mix("nave", -4, loop=False)
    x = shelf(compress(x * db(-20 - loudness(x)), -20, 1.5, 0.03, 0.35), 1800, 4)
    return x[: n_of(8.5)] * curve([(0, 1), (5.0, 1), (8.4, 0), (8.5, 0)])[:, None]
