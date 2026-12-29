"""Ravens: one that sits, and the parts of one that flies. They look along +z."""

import math

import numpy as np

from pieces import piece
from shapes import CLOTH, IRON, turn

FEATHER = np.array([0.105, 0.112, 0.140])


def skin(m, stations, sides=10, x=0.0, tint=FEATHER):
    """A body along z from (z, height, half its width, half its thickness)."""
    a = np.arange(sides) / sides * 2 * math.pi
    loops = [[(x + w * math.cos(t), y + h * math.sin(t), z) for t in a] for z, y, w, h in stations]
    m.rings(loops, CLOTH, tint, hard=0.2)


def beak(m, tip, root):
    m.rod([root, (np.asarray(root) + tip) / 2 + (0, 0.004, 0), tip], [0.017, 0.012, 0.002], IRON, 6, 0.55)


@piece("raven", variants=1, held=True)
def raven(m):
    """Sits with folded wings."""
    skin(m, [(-0.16, 0.160, 0.012, 0.012), (-0.10, 0.172, 0.050, 0.044), (0.0, 0.200, 0.072, 0.068), (0.08, 0.236, 0.066, 0.066),
             (0.135, 0.274, 0.046, 0.050), (0.165, 0.306, 0.041, 0.042), (0.205, 0.312, 0.034, 0.034), (0.228, 0.309, 0.014, 0.015)])
    skin(m, [(-0.345, 0.112, 0.046, 0.005), (-0.25, 0.132, 0.042, 0.008), (-0.12, 0.160, 0.028, 0.016)], 8)
    for s in (-1, 1):
        skin(m, [(-0.285, 0.142, 0.008, 0.012), (-0.18, 0.166, 0.016, 0.034), (-0.04, 0.196, 0.022, 0.054), (0.06, 0.226, 0.020, 0.050), (0.105, 0.240, 0.008, 0.018)], 8, s * 0.060, FEATHER * 0.8)
        m.rod([(s * 0.030, 0.150, 0.015), (s * 0.034, 0.075, 0.006), (s * 0.036, 0.008, 0.026)], [0.012, 0.007, 0.006], IRON, 5, 0.5)
        for a in (-0.5, 0.0, 0.5):
            m.rod([(s * 0.036, 0.008, 0.026), (s * 0.036 + 0.05 * math.sin(a), 0.004, 0.026 + 0.05 * math.cos(a))], [0.006, 0.003], IRON, 4, 0.5)
        m.stone((s * 0.031, 0.318, 0.196), (0.012, 0.012, 0.012), IRON, 2.2, 8)
    beak(m, np.array([0.0, 0.292, 0.312]), (0.0, 0.307, 0.215))


@piece("raven_body", variants=1, held=True)
def raven_body(m):
    """Stretched out in flight, without its wings; the origin lies between them."""
    skin(m, [(-0.20, -0.004, 0.014, 0.010), (-0.12, -0.006, 0.046, 0.036), (0.0, -0.010, 0.066, 0.054), (0.10, 0.0, 0.052, 0.048),
             (0.165, 0.012, 0.038, 0.038), (0.205, 0.016, 0.040, 0.040), (0.245, 0.014, 0.030, 0.030), (0.262, 0.012, 0.013, 0.014)])
    skin(m, [(-0.40, 0.0, 0.072, 0.004), (-0.33, 0.0, 0.078, 0.005), (-0.15, -0.002, 0.026, 0.014)], 8)
    beak(m, np.array([0.0, 0.002, 0.345]), (0.0, 0.012, 0.25))


@piece("raven_wing", variants=1, held=True)
def raven_wing(m):
    """One spread wing along +x, hinged at the origin; turned over it is the other one."""
    line = [(0, 0.055), (0.16, 0.095), (0.27, 0.080), (0.40, 0.040), (0.52, 0.002), (0.445, -0.012), (0.505, -0.055), (0.42, -0.056),
            (0.465, -0.105), (0.375, -0.098), (0.40, -0.145), (0.31, -0.128), (0.17, -0.142), (0, -0.115)]
    start = m.mark()
    m.extrude(line[::-1], 0.009, CLOTH, 0.003, FEATHER)
    m.move(start, turn((1, 0, 0), math.pi / 2))
