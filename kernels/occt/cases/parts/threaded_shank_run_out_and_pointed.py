"""An M6 screw's threaded shank, its thread run out and its end pointed. The shank turned from the
outline (0, 0), (3, 0), (3, 0.5), (r₁, 3), (r₁, 15.8), (r₁ − 0.2, 16), (0, 16), r₁ = 3 − 5√3/16;
the external thread of pitch 1, right-handed, of the metric basic profile (width along the axis
1/8 + (3 − ρ)·2/√3 at radius ρ, centred on z = k + 1/2 + φ/2π) from z = 0.5, cut off by the point's
45° cone, joined to it."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepPrimAPI import BRepPrimAPI_MakeRevol
from OCP.TopAbs import TopAbs_FACE
from OCP.gp import gp, gp_Pnt

from bench import Refused
from sweep import found, moved, piped, thread_path, threaded_motion

PITCH = 1.0
LENGTH = 16.0
MAJOR = 3.0
TOP = 0.5
RUNOUT = 2.5
SPANS = 36  # the ridge is swept a span at a time: OCCT's Booleans find nothing on a sheet wound once


def boolean(op, a, b, what):
    result = op(a, b)
    if not result.IsDone():
        raise Refused(f"{op.__name__} could not {what}")
    return result.Shape()


def face(points):
    polygon = BRepBuilderAPI_MakePolygon()
    for p in points:
        polygon.Add(gp_Pnt(*p))
    polygon.Close()
    return BRepBuilderAPI_MakeFace(polygon.Wire(), True).Face()


def turned(outline):
    """The solid the outline of (radius, height) points in the half-plane y = 0 turns about z."""
    return BRepPrimAPI_MakeRevol(face([(r, 0, z) for r, z in outline]), gp.OZ_s()).Shape()


def build():
    minor = MAJOR - 5 / 16 * math.sqrt(3) * PITCH
    tip = minor - 0.2
    shank = turned([(0, 0), (MAJOR, 0), (MAJOR, TOP), (minor, TOP + RUNOUT),
                    (minor, LENGTH - (minor - tip)), (tip, LENGTH), (0, LENGTH)])
    # the ridge's trapezoid in the half-plane y = 0, centred on z = −0.5, reaching 0.1 inside the
    # core, carried along the screw from a turn below the runout to a turn past the end
    w = lambda r: PITCH / 8 + (MAJOR - r) * 2 / math.sqrt(3)
    base, z = minor - 0.1 * PITCH, TOP - PITCH
    section = face([(base, 0, z - w(base) / 2), (MAJOR, 0, z - w(MAJOR) / 2),
                    (MAJOR, 0, z + w(MAJOR) / 2), (base, 0, z + w(base) / 2)])
    stop = 360 * (LENGTH - TOP + 2 * PITCH) / PITCH
    ridge = None
    for k in range(SPANS):
        a, b = stop * k / SPANS, stop * (k + 1) / SPANS
        at_a, at_b = (found(moved(section, threaded_motion(PITCH, 0, 0, d)), TopAbs_FACE)
                      for d in (a, b))
        piece = piped(thread_path(PITCH, 0, a, b), at_a, at_b)
        ridge = piece if ridge is None else boolean(BRepAlgoAPI_Fuse, ridge, piece,
                                                    "join the ridge's pieces")
    # kept from the runout's start up to the point's cone, the 45° cone through (r₁ − 0.2, 16)
    point = turned([(0, TOP), (MAJOR + 1, TOP), (MAJOR + 1, LENGTH - (MAJOR + 1 - tip)),
                    (tip, LENGTH), (0, LENGTH)])
    ridge = boolean(BRepAlgoAPI_Common, ridge, point, "cut the ridge off at the point")
    return boolean(BRepAlgoAPI_Fuse, shank, ridge, "join the thread to the shank")
