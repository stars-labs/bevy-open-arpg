"""Sculpted stone: the saints who look on, a mourner, an obelisk, a head that fell."""

from pathlib import Path

import numpy as np

from pieces import piece
from shapes import ASHLAR, turn, unit

# Read at once: the builders run in parallel and must not share an open archive.
with np.load(Path(__file__).parent / "statues.npz") as archive:
    FORMS = dict(archive)

PALE = np.array([1.42, 1.40, 1.36])


def carved(m, name, spin=None, sink=0.0):
    """A sculpted form with the directions of its full surface."""
    p, n = FORMS[name + "_p"].astype(float), FORMS[name + "_n"].astype(float)
    if spin is not None:
        p, n = p @ np.asarray(spin).T, n @ np.asarray(spin).T
        p[:, 1] -= p[:, 1].min()
    p[:, 1] -= sink
    m.add(p, unit(n), FORMS[name + "_f"].astype(int), ASHLAR, PALE)


@piece("saint", variants=1)
def saint(m):
    """A hooded saint with a sword, 2.6 m high; stands on a plinth or, larger, beside a gate."""
    carved(m, "saint")


@piece("mourner", variants=1)
def mourner(m):
    """A veiled figure bent over a grave, 1.5 m high."""
    carved(m, "mourner")


@piece("obelisk", variants=1)
def obelisk(m):
    """A tall stone with worn signs, 3.6 m high."""
    carved(m, "obelisk")


@piece("fallen_head", variants=1)
def fallen_head(m):
    """The head of a colossal saint, half sunk in the ground."""
    carved(m, "fallenhead", turn((0, 0, 1), 0.35), 0.22)
