"""A bottle cap knurled outside and threaded inside. The panel, radius 14.75 from z = 10.4 to 11.6,
over the skirt from radius 13.85 to 14.75 down to z = 0; 90 flat-topped teeth out to 15.05 round
the skirt from z = 1 to 10.2, each on half its pitch; and an internal thread of pitch 2.7,
right-handed, its ridge from the skirt in to radius 12.8 (width along the axis
0.675 + (ρ − 12.8)·2/√3 at radius ρ, centred on z = 2 + 2.7(k + φ/2π)), from z = 2 to 8.8."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakePolygon, BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol
from OCP.GC import GC_MakeArcOfCircle
from OCP.TopAbs import TopAbs_FACE
from OCP.gp import gp, gp_Ax2, gp_Circ, gp_Dir, gp_Pnt, gp_Vec

from bench import Refused
from sweep import found, moved, piped, thread_path, threaded_motion

INSIDE, OUTSIDE, HEIGHT, PANEL = 13.85, 14.75, 11.6, 1.2
SPANS = 8  # the ridge is swept a span at a time: OCCT's Booleans find nothing on a sheet wound once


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


def knurl():
    """The skirt's circle with the 90 teeth on every other half pitch, less the circle 0.15 inside
    the skirt's outside, from z = 1 to 10.2."""
    teeth, peak, z0, z1 = 90, OUTSIDE + 0.3, 1.0, HEIGHT - 1.4
    step = 2 * math.pi / teeth
    at = lambda r, a: gp_Pnt(r * math.cos(a), r * math.sin(a), z0)
    circle = gp_Circ(gp_Ax2(gp_Pnt(0, 0, z0), gp_Dir(0, 0, 1)), OUTSIDE)
    wire = BRepBuilderAPI_MakeWire()
    for k in range(teeth):
        a = step * k
        wire.Add(BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(circle, a, a + step / 2, True).Value()).Edge())
        tooth = [at(OUTSIDE, a + 0.5 * step), at(peak, a + 0.625 * step), at(peak, a + 0.875 * step),
                 at(OUTSIDE, a + step)]
        for p, q in zip(tooth, tooth[1:]):
            wire.Add(BRepBuilderAPI_MakeEdge(p, q).Edge())
    ring = BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()
    inner = gp_Circ(gp_Ax2(gp_Pnt(0, 0, z0), gp_Dir(0, 0, -1)), OUTSIDE - 0.15)
    hole = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(inner).Edge()).Wire()
    ring = BRepBuilderAPI_MakeFace(ring)
    ring.Add(hole)
    return BRepPrimAPI_MakePrism(ring.Face(), gp_Vec(0, 0, z1 - z0)).Shape()


def thread():
    """The ridge's trapezoid in the half-plane y = 0, centred on z = −0.7, reaching 0.25 into the
    skirt, carried along the screw a turn past each end and kept between z = 2 and 8.8."""
    pitch, crest, z0, z1 = 2.7, INSIDE - 1.05, 2.0, 8.8
    base = INSIDE + 0.25
    w = lambda r: pitch / 4 + (r - crest) * 2 / math.sqrt(3)
    z = z0 - pitch
    section = face([(base, 0, z - w(base) / 2), (crest, 0, z - w(crest) / 2),
                    (crest, 0, z + w(crest) / 2), (base, 0, z + w(base) / 2)])
    stop = 360 * (z1 - z0 + 2 * pitch) / pitch
    ridge = None
    for k in range(SPANS):
        a, b = stop * k / SPANS, stop * (k + 1) / SPANS
        at_a, at_b = (found(moved(section, threaded_motion(pitch, 0, 0, d)), TopAbs_FACE)
                      for d in (a, b))
        piece = piped(thread_path(pitch, 0, a, b), at_a, at_b)
        ridge = piece if ridge is None else boolean(BRepAlgoAPI_Fuse, ridge, piece,
                                                    "join the ridge's pieces")
    between = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, z0), gp_Dir(0, 0, 1)), base + 1,
                                       z1 - z0).Shape()
    return boolean(BRepAlgoAPI_Common, ridge, between, "keep the ridge between its ends")


def build():
    under = HEIGHT - PANEL
    outline = [(0, under), (INSIDE, under), (INSIDE, 0), (OUTSIDE, 0), (OUTSIDE, HEIGHT), (0, HEIGHT)]
    shell = BRepPrimAPI_MakeRevol(face([(r, 0, z) for r, z in outline]), gp.OZ_s()).Shape()
    cap = boolean(BRepAlgoAPI_Fuse, shell, knurl(), "join the knurl to the skirt")
    return boolean(BRepAlgoAPI_Fuse, cap, thread(), "join the thread to the skirt")
