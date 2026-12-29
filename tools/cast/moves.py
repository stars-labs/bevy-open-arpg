"""The moves of the game and what they are made of.

A move is a list of keys, each one a moment of a clip of the library. The key marked `hit` is
the moment of contact, or of the release of a shot. The rules decide how long wind-up and
recovery last; the figure stretches the move so that the hit falls on the rules' moment, and
lets the last 0.15 s before it run at their own speed.
"""

from typing import NamedTuple


class Key(NamedTuple):
    clip: str
    share: float  # which moment of the clip
    time: float | None = None  # seconds from the key before; None: as long as the clip takes
    ease: str = "even"  # how the body gets here: even, in (gathers speed), out (comes to rest), both
    hit: bool = False
    legs: tuple = ()  # (clip, share): hips and legs of another moment
    bend: tuple = ()  # (bone, degrees about the axes right, up, ahead), …
    mirror: bool = False


class Move(NamedTuple):
    keys: tuple[Key, ...]
    loop: bool = False


K = Key


def gait(clip):
    return Move((K(clip, 0.0), K(clip, 1.0)), loop=True)


def part(clip, start=0.0, end=1.0):
    return Move((K(clip, start), K(clip, end)))


def strike(clip, start, hit, end):
    return Move((K(clip, start), K(clip, hit, hit=True), K(clip, end)))


def move(*keys):
    return Move(keys)


SWING, SLAM = "two-handed-horizontal-swing", "two-handed-overhead-slam"
# Wide and low, and a long step ahead with the left foot.
LOW, STEP = ("two-hand-blast", 0.0), ("spear-thrust", 0.36)
# Arms out, chest and face up.
OPEN = (("spine_02", -20, 0, 0), ("neck_01", -14, 0, 0), ("upperarm_r", 12, 0, -48), ("upperarm_l", 12, 0, 48), ("lowerarm_r", -20, 0, -14), ("lowerarm_l", -20, 0, 14))
# A heavy blade held low beside the body, its point ahead of the foot.
GUARD = (("upperarm_r", -14, 0, -16), ("lowerarm_r", -18, 0, 0), ("hand_r", 48, 0, 0), ("upperarm_l", 4, 0, 12))


def whirl(turns):
    """The body turns with the weapon held out and strikes every two thirds of a turn."""
    keys = [K(SWING, 0.10, legs=LOW), K(SWING, 0.27, 0.30, "out", legs=LOW, bend=(("pelvis", 0, -70, 0),))]
    steps = turns * 3
    for i in range(steps + 1):
        keys.append(K(SWING, 0.40, 0.12 if i == 0 else 0.11, hit=i % 2 == 0 and i < steps, legs=LOW, bend=(("spine_02", 8, 0, 0), ("pelvis", 0, i * 120, 0))))
    keys.append(K(SWING, 0.60, 0.16, "out", legs=LOW, bend=(("pelvis", 0, steps * 120 + 30, 0),)))
    keys.append(K(SWING, 0.75, 0.25, "both", bend=(("pelvis", 0, steps * 120, 0),)))
    return Move(tuple(keys))


MOVES = {
    # standing
    "idle": gait("idle-subtle"),
    "idle_guard": Move((K("idle-subtle", 0.0, bend=GUARD), K("idle-subtle", 1.0, bend=GUARD)), loop=True),
    "idle_shield": gait("idle-shield"),
    "idle_polearm": gait("polearm-idle"),
    "idle_heavy": gait("idle-hurt"),
    "idle_dead_2": gait("zombie-idle-2"),
    "idle_talk": gait("idle-talking"),
    "idle_arms": gait("idle-foldarms"),
    "idle_float": gait("levitate-idle"),
    "kneel": gait("fixing-kneeling"),
    # going
    "walk": gait("walk"),
    "walk_large": gait("walk-large"),
    "walk_stealth": gait("walk-stealth"),
    "walk_dead": gait("zombie-walk"),
    "jog": gait("jog"),
    "sprint": gait("sprint"),
    "run_stealth": gait("run-stealth"),
    "run_dead": gait("zombie-run"),
    # blades: the first three are one combination, each begins where the one before ends
    "slash_a": move(K("sword-regular-a", 0.0), K("sword-regular-a", 0.61, hit=True), K("sword-regular-a", 1.0), K("sword-regular-a-rec", 0.0, 0.02), K("sword-regular-a-rec", 0.25)),
    "slash_b": move(K("sword-regular-b", 0.10), K("sword-regular-b", 0.475, hit=True), K("sword-regular-b", 0.88), K("sword-regular-b-rec", 0.0, 0.02), K("sword-regular-b-rec", 0.28)),
    "slash_c": strike("sword-regular-c", 0.22, 0.405, 0.74),
    "slash": strike("sword-attack", 0.0, 0.29, 0.52),
    "cleave": move(
        K("sword-attack", 0.0),
        K("sword-attack", 0.21, bend=(("spine_01", -18, 0, 0),)),
        K("sword-attack", 0.30, hit=True, legs=STEP, bend=(("spine_01", 16, 0, 0),)),
        K("sword-attack", 0.46, legs=STEP, bend=(("spine_01", 20, 0, 0),)),
        K("sword-attack", 0.98, 0.45, "both"),
    ),
    "swing": move(
        K(SWING, 0.0),
        K(SWING, 0.26, bend=(("spine_01", 0, -26, 0), ("spine_02", -8, -12, 0))),
        K(SWING, 0.375, hit=True, legs=STEP, bend=(("spine_01", 8, 10, 0),)),
        K(SWING, 0.56, legs=STEP, bend=(("spine_01", 10, 34, 0),)),
        K(SWING, 0.80, 0.35, "both"),
    ),
    "slam": move(
        K(SLAM, 0.0),
        K(SLAM, 0.30, bend=(("spine_01", -12, 0, 0),)),
        K(SLAM, 0.43, hit=True, legs=STEP, bend=(("spine_01", 14, 0, 0),)),
        K(SLAM, 0.60, legs=STEP, bend=(("spine_01", 18, 0, 0),)),
        K(SLAM, 0.86, 0.45, "both"),
    ),
    "leap_slam": strike("jump-attack", 0.12, 0.53, 0.90),
    "pound": strike("attack-ground-pound", 0.12, 0.615, 0.92),
    "dash_cut": strike("sword-dash-rm", 0.06, 0.205, 0.74),
    "stab": strike("melee-hook", 0.15, 0.62, 1.0),
    "whirl": whirl(2),
    "dual": move(
        K("dual-wield-cross-slash", 0.0),
        K("dual-wield-cross-slash", 0.21),
        K("dual-wield-cross-slash", 0.32, hit=True, legs=STEP),
        K("dual-wield-combo", 0.46, 0.18, "out"),
        K("dual-wield-combo", 0.62, 0.16, "in", hit=True, legs=STEP),
        K("dual-wield-combo", 0.92),
    ),
    "hook": move(K("melee-hook", 0.10), K("melee-hook", 0.60, hit=True), K("melee-hook", 1.0), K("melee-hook-rec", 0.0, 0.02), K("melee-hook-rec", 0.6)),
    "scratch": move(
        K("zombie-scratch", 0.10),
        K("zombie-scratch", 0.27),
        K("zombie-scratch", 0.335, hit=True),
        K("zombie-scratch", 0.27, 0.15, "both", mirror=True),
        K("zombie-scratch", 0.335, 0.11, hit=True, mirror=True),
        K("zombie-scratch", 0.50, mirror=True),
    ),
    "chop": move(
        K("one-hand-slash-combo", 0.0),
        K("one-hand-slash-combo", 0.20, bend=(("spine_01", -10, -16, 0),)),
        K("one-hand-slash-combo", 0.29, hit=True, legs=STEP, bend=(("spine_01", 12, 10, 0),)),
        K("one-hand-slash-combo", 0.36, legs=STEP, bend=(("spine_01", 14, 16, 0),)),
        K("one-hand-slash-combo", 0.92, 0.40, "both"),
    ),
    "reap": move(
        K("chop-wood", 0.60),
        K("chop-wood", 1.0, bend=(("spine_01", -14, 0, 0),)),
        K("chop-wood", 0.0, 0.03),
        K("chop-wood", 0.15, hit=True, legs=STEP, bend=(("spine_01", 16, 0, 0),)),
        K("chop-wood", 0.42, 0.40, "in", legs=(SLAM, 0.0), bend=(("spine_01", -22, -20, 0),)),
        K("chop-wood", 0.60, 0.3, "both"),
    ),
    "shield_bash": move(
        K("idle-shield", 0.0),
        K("shield-dash-rm", 0.0, 0.40, "out"),
        K("shield-dash-rm", 0.20, 0.14, "in", hit=True),
        K("shield-dash-rm", 0.50, 0.30),
        K("shield-dash-rm", 0.80),
    ),
    "charge": move(
        K("zombie-scratch", 0.0),
        K("zombie-scratch", 0.27, 0.40, "out"),
        K("shield-dash-rm", 0.15, 0.20, "both", legs=("sprint", 0.0)),
        K("shield-dash-rm", 0.40, 0.45, hit=True, legs=("sprint", 0.7)),
        K("shield-dash-rm", 0.55, 0.20, "out"),
        K("shield-dash-rm", 0.85),
    ),
    # shots
    "bow_quick": move(
        K("bow-pull", 0.10, legs=STEP),
        K("bow-pull", 0.46, 0.22, "out", hit=True, legs=STEP),
        K("bow-release", 0.15, 0.05, "out", legs=STEP),
        K("bow-release", 0.40, 0.10, legs=STEP),
        K("bow-pull", 0.10, 0.25, "both", legs=STEP),
    ),
    "bow": move(
        K("bow-pull", 0.02),
        K("bow-pull", 0.12, 0.16, "both", legs=STEP),
        K("bow-pull", 0.46, 0.34, "out", hit=True, legs=LOW),
        K("bow-release", 0.15, 0.05, "out", legs=LOW),
        K("bow-release", 0.60, 0.22, legs=LOW),
        K("bow-pull", 0.10, 0.30, "both", legs=STEP),
    ),
    "bow_high": move(
        K("bow-pull", 0.02),
        K("bow-pull", 0.12, 0.16, "both", legs=STEP, bend=(("spine_02", -12, 0, 0),)),
        K("bow-pull", 0.46, 0.34, "out", hit=True, legs=LOW, bend=(("spine_01", -22, 0, 0), ("spine_03", -26, 0, 0))),
        K("bow-release", 0.15, 0.05, "out", legs=LOW, bend=(("spine_01", -22, 0, 0), ("spine_03", -26, 0, 0))),
        K("bow-release", 0.60, 0.22, legs=LOW, bend=(("spine_01", -22, 0, 0), ("spine_03", -26, 0, 0))),
        K("bow-pull", 0.10, 0.30, "both", legs=STEP),
    ),
    "vault_shot": move(
        K("dodge-back", 0.06),
        K("dodge-back", 0.27, 0.12, "out"),
        K("bow-pull", 0.46, 0.18, "both", hit=True, legs=("dodge-back", 0.42)),
        K("bow-release", 0.15, 0.05, "out", legs=("dodge-back", 0.55)),
        K("bow-release", 0.40, 0.15, legs=("dodge-back", 0.70)),
        K("bow-pull", 0.10, 0.22, "both", legs=STEP),
    ),
    # spells: with the staff, with the free hand, thrown, with both hands, called down
    "cast": move(
        K("knife-throw", 0.02),
        K("knife-throw", 0.19, 0.20, "out", legs=STEP, bend=(("spine_01", -6, -22, 0),)),
        K("knife-throw", 0.38, 0.11, "in", hit=True, legs=STEP, bend=(("spine_01", 8, 18, 0),)),
        K("knife-throw", 0.48, 0.16, "out", legs=STEP, bend=(("spine_01", 10, 24, 0),)),
        K("knife-throw", 0.80, 0.30, "both"),
    ),
    "cast_palm": move(
        K("knife-throw", 0.80),
        K("overhandthrow", 0.16, 0.18, "out", mirror=True),
        K("spell-simple-shoot", 0.10, 0.10, "in", hit=True, legs=STEP, bend=(("spine_01", 10, -14, 0),)),
        K("spell-simple-shoot", 0.60, 0.16, legs=STEP, bend=(("spine_01", 8, -10, 0),)),
        K("spell-simple-exit", 0.90, 0.30, "both"),
    ),
    "throw": strike("spear-throw", 0.02, 0.50, 0.82),
    "blast": move(
        K("spell-simple-exit", 0.95),
        K("power-up", 0.0, 0.26, "out", bend=(("spine_01", -8, -34, 0),)),
        K("two-hand-blast", 0.0, 0.10, "in", hit=True, legs=STEP),
        K("two-hand-blast", 1.0, 0.22, legs=STEP),
        K("spell-simple-exit", 0.95, 0.35, "both"),
    ),
    "summon": move(
        K("spell-simple-exit", 0.95),
        K("power-up", 0.0, 0.28, "out"),
        K("cheer-one-arms", 0.36, 0.20, "both", hit=True),
        K("cheer-one-arms", 0.62),
        K("spell-simple-exit", 0.95, 0.40, "both"),
    ),
    "sing": move(
        K("idle-subtle", 0.0),
        K("power-up", 0.0, 0.40, "out"),
        K("cheer-two-arms", 0.47, 0.35, "both", hit=True, bend=(("spine_02", -14, 0, 0),)),
        K("cheer-two-arms", 0.85, bend=(("spine_02", -14, 0, 0),)),
        K("idle-subtle", 0.0, 0.45, "both"),
    ),
    "power_up": move(
        K("idle-subtle", 0.0),
        K("power-up", 0.0, 0.22, "out"),
        K("idle-subtle", 0.0, 0.14, "in", hit=True, legs=LOW, bend=OPEN),
        K("idle-subtle", 0.1, 0.25, legs=LOW, bend=OPEN),
        K("idle-subtle", 0.0, 0.35, "both"),
    ),
    "burst": strike("power-burst", 0.02, 0.47, 0.75),
    "palm_down": strike("power-burst", 0.33, 0.47, 0.70),
    "roar": move(
        K("zombie-yell", 0.0),
        K("zombie-yell", 0.50, 0.45, "both"),
        K("idle-subtle", 0.0, 0.18, "in", hit=True, legs=LOW, bend=OPEN),
        K("idle-subtle", 0.2, 0.60, legs=LOW, bend=(*OPEN, ("spine_01", -8, 0, 0))),
        K("zombie-yell", 0.95, 0.45, "both"),
    ),
    # getting out of the way, getting hurt
    "roll": strike("roll", 0.10, 0.58, 0.80),
    "dodge_back": strike("dodge-back", 0.05, 0.42, 0.85),
    "hit_chest": part("hit-chest"),
    "hit_head": part("hit-head"),
    "knocked": part("hit-knockback"),
    "death_a": part("death-a"),
    "death_b": part("death-b"),
    "death_c": part("death-c"),
    "death_d": part("death-d"),
    "rise": part("zombie-rise"),
    # hands
    "interact": part("interact"),
    # from one knee to the feet
    "rise": move(K("kneel", 1.0), K("kneel", 0.92, 0.35), K("kneel", 0.30, 0.80, "both"), K("idle-subtle", 0.0, 0.45, "out")),
    "open": part("chest-open"),
    "pray": part("pray"),
}
