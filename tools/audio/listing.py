"""The list of sounds. Each generator says with @sound what it makes and how the game plays it."""
from typing import Callable, NamedTuple

SOUNDS = {}
_group = ""


class Sound(NamedTuple):
    make: Callable  # make(n) returns variant n = 0, 1, …
    group: str
    files: int
    loud: float  # how loud it is in the game: LUFS of the loudest 0.4 s (effects) or of the whole (loops, music)
    pitch: float  # random change of the speed, share
    reach: float  # metres until it is inaudible, 0: no place
    most: int  # at the same time
    gap: float  # seconds between two starts
    turns: bool  # runs in a loop
    soft: bool  # starts softly: no attack is looked for


def group(name):
    """The heading in sounds.ron for the sounds that follow."""
    global _group
    _group = name


def sound(name, files, loud, pitch=0.0, reach=0.0, most=1, gap=0.0, turns=False, soft=False):
    def note(make):
        SOUNDS[name] = Sound(make, _group, files, loud, pitch, reach, most, gap, turns, soft)
        return make

    return note
