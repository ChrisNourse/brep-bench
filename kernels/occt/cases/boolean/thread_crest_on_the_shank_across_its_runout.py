"""An M8 thread joined to its shank, its crest lying on the plain shank across the runout. The
shank turned from the outline (0, 0), (4, 0), (4, 7.5), (r₁, 10.625), (r₁, 18.125), (0, 18.125),
r₁ = 4 − 5√3·1.25/16; its external thread of pitch 1.25, right-handed, of the metric basic profile
(width along the axis 1.25/8 + (4 − ρ)·2/√3 at radius ρ, centred on z = 1.25(k + φ/2π)) from
z = 6.25 to 15.625, cut square at both, united with it."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakeRevol
from OCP.TopAbs import TopAbs_FACE
from OCP.gp import gp, gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from sweep import found, moved, piped, thread_path, threaded_motion

PITCH = 1.25
MAJOR = 4.0
FROM, TO = 6.25, 15.625
SPANS = 20  # the ridge is swept a span at a time: OCCT's Booleans find nothing on a sheet wound once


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


def build():
    minor = MAJOR - 5 / 16 * math.sqrt(3) * PITCH
    outline = [(0, 0), (MAJOR, 0), (MAJOR, 7.5), (minor, 10.625), (minor, 18.125), (0, 18.125)]
    shank = BRepPrimAPI_MakeRevol(face([(r, 0, z) for r, z in outline]), gp.OZ_s()).Shape()
    # the ridge's trapezoid in the half-plane y = 0, centred on z = 5, reaching 0.1 pitch inside
    # the core, carried along the screw from a turn below the thread's start to a turn past its end
    w = lambda r: PITCH / 8 + (MAJOR - r) * 2 / math.sqrt(3)
    base, z = minor - 0.1 * PITCH, FROM - PITCH
    section = face([(base, 0, z - w(base) / 2), (MAJOR, 0, z - w(MAJOR) / 2),
                    (MAJOR, 0, z + w(MAJOR) / 2), (base, 0, z + w(base) / 2)])
    stop = 360 * (TO - FROM + 2 * PITCH) / PITCH
    ridge = None
    for k in range(SPANS):
        a, b = stop * k / SPANS, stop * (k + 1) / SPANS
        at_a, at_b = (found(moved(section, threaded_motion(PITCH, 0, 0, d)), TopAbs_FACE)
                      for d in (a, b))
        piece = piped(thread_path(PITCH, 0, a, b), at_a, at_b)
        ridge = piece if ridge is None else boolean(BRepAlgoAPI_Fuse, ridge, piece,
                                                    "join the ridge's pieces")
    between = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, FROM), gp_Dir(0, 0, 1)), MAJOR + 1,
                                       TO - FROM).Shape()
    ridge = boolean(BRepAlgoAPI_Common, ridge, between, "cut the ridge square at its ends")
    return boolean(BRepAlgoAPI_Fuse, shank, ridge, "join the thread to the shank")
