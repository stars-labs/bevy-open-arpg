"""The moves of the game and where they come from.

`hit` is the moment of contact (or of the release of a shot) as a share of the clip, `start`
and `end` cut off what the game does not need. The rules decide how long wind-up and
recovery last; the figure stretches the clip so that `hit` falls on the rules' moment.
"""

from typing import NamedTuple


class Move(NamedTuple):
    source: str
    hit: float = 0.0
    start: float = 0.0
    end: float = 1.0
    loop: bool = False


def gait(source):
    return Move(source, loop=True)


MOVES = {
    # standing
    "idle": gait("idle-subtle"),
    "idle_sword": gait("idle-sword"),
    "idle_shield": gait("idle-shield"),
    "idle_polearm": gait("polearm-idle"),
    "idle_heavy": gait("idle-hurt"),
    "idle_dead": gait("zombie-idle"),
    "idle_dead_2": gait("zombie-idle-2"),
    "idle_talk": gait("idle-talking"),
    "idle_arms": gait("idle-foldarms"),
    "idle_float": gait("levitate-idle"),
    "sit": gait("sit-ground-idle"),
    "kneel": gait("fixing-kneeling"),
    "stunned": gait("dizzy"),
    # going
    "walk": gait("walk"),
    "walk_large": gait("walk-large"),
    "walk_stealth": gait("walk-stealth"),
    "walk_dead": gait("zombie-walk"),
    "walk_dead_2": gait("zombie-walk-2"),
    "walk_dead_3": gait("zombie-walk-3"),
    "jog": gait("jog"),
    "sprint": gait("sprint"),
    "run_stealth": gait("run-stealth"),
    "run_polearm": gait("polearm-run"),
    "run_dead": gait("zombie-run"),
    # blades
    "slash_a": Move("sword-regular-a"),
    "slash_b": Move("sword-regular-b"),
    "slash_c": Move("sword-regular-c"),
    "slash": Move("sword-attack"),
    "swing": Move("two-handed-horizontal-swing"),
    "slam": Move("two-handed-overhead-slam"),
    "leap_slam": Move("jump-attack"),
    "pound": Move("attack-ground-pound"),
    "dash_cut": Move("sword-dash-rm"),
    "stab": Move("dagger-stab"),
    "dual": Move("dual-wield-cross-slash"),
    "hook": Move("melee-hook"),
    "scratch": Move("zombie-scratch"),
    "thrust": Move("spear-thrust"),
    "staff_combo": Move("staff-combo"),
    "staff_spin": Move("staff-spin"),
    "chop": Move("chop-wood"),
    "kick": Move("kick-front"),
    "shield_bash": Move("shield-oneshot"),
    # shots and spells
    "bow": Move("bow"),
    "bow_pull": Move("bow-pull"),
    "bow_release": Move("bow-release"),
    "throw": Move("overhandthrow"),
    "cast": Move("spell-simple-shoot"),
    "cast_hold": gait("spell-simple-idle"),
    "blast": Move("two-hand-blast"),
    "burst": Move("power-burst"),
    "power_up": Move("power-up"),
    "summon": Move("cheer-two-arms"),
    "roar": Move("zombie-yell"),
    "rage": Move("angry"),
    # getting out of the way, getting hurt
    "roll": Move("roll"),
    "dodge_back": Move("dodge-back"),
    "slide": Move("slide"),
    "hit_chest": Move("hit-chest"),
    "hit_head": Move("hit-head"),
    "knocked": Move("hit-knockback"),
    "death_a": Move("death-a"),
    "death_b": Move("death-b"),
    "death_c": Move("death-c"),
    "death_d": Move("death-d"),
    "rise": Move("zombie-rise"),
    # hands
    "interact": Move("interact"),
    "open": Move("chest-open"),
    "pick_up": Move("pick-up"),
    "drink": Move("consume"),
    "pray": Move("pray"),
}
