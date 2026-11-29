"""An M6 hex nut with its thread, countersunk at both ends. The hexagon 10 across its flats, its
corners on the x axis and every 60°, from z = 0 to 5.2, bored at radius 3; an internal thread of
pitch 1, right-handed, of the metric basic profile (its ridge from the bore in to the minor radius
3 − 5√3/16, its width along the axis 1/4 + (ρ − r₁)·2/√3 at radius ρ, centred on z = k + φ/2π),
joined to the bore's wall; both ends countersunk at 120° to radius 3.24 at the face."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.TopAbs import TopAbs_FACE
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt, gp_Vec

from bench import Refused
from sweep import found, moved, piped, thread_path, threaded_motion

HEIGHT = 5.2
PITCH = 1.0
BORE = 3.0
SINK = 3.24
SPANS = 16  # the ridge is swept a span at a time: OCCT's Booleans find nothing on a sheet wound once


def boolean(op, a, b, what):
    result = op(a, b)
    if not result.IsDone():
        raise Refused(f"{op.__name__} could not {what}")
    return result.Shape()


def face(points):
    """The planar face on the closed polygon through `points`."""
    polygon = BRepBuilderAPI_MakePolygon()
    for p in points:
        polygon.Add(gp_Pnt(*p))
    polygon.Close()
    return BRepBuilderAPI_MakeFace(polygon.Wire(), True).Face()


def ridge():
    """The thread's ridge, its trapezoid in the half-plane y = 0 centred on z = −1, carried along
    the screw a turn past each face, kept between the faces; it reaches 0.1 past the bore into the
    wall, so that the join does not meet it face to face."""
    minor = BORE - 5 / 16 * math.sqrt(3) * PITCH
    base = BORE + 0.1 * PITCH
    w = lambda r: PITCH / 4 + (r - minor) * 2 / math.sqrt(3)
    z = -PITCH
    section = face([(base, 0, z - w(base) / 2), (minor, 0, z - w(minor) / 2),
                    (minor, 0, z + w(minor) / 2), (base, 0, z + w(base) / 2)])
    stop = 360 * (HEIGHT + 2 * PITCH) / PITCH
    swept = None
    for k in range(SPANS):
        a, b = stop * k / SPANS, stop * (k + 1) / SPANS
        at_a, at_b = (found(moved(section, threaded_motion(PITCH, 0, 0, d)), TopAbs_FACE)
                      for d in (a, b))
        piece = piped(thread_path(PITCH, 0, a, b), at_a, at_b)
        swept = piece if swept is None else boolean(BRepAlgoAPI_Fuse, swept, piece,
                                                    "join the ridge's pieces")
    between = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1)), base + 1,
                                       HEIGHT).Shape()
    return boolean(BRepAlgoAPI_Common, swept, between, "keep the ridge between the faces")


def countersink(face_z, out):
    """The 120° countersink at the face z = `face_z`, opening away from the nut along `out`: the
    cone from its apex on the axis, SINK in radius at the face, reaching 1 past it."""
    t = math.tan(math.pi / 3)
    depth = SINK / t
    axis = gp_Ax2(gp_Pnt(0, 0, face_z - out * depth), gp_Dir(0, 0, out))
    return BRepPrimAPI_MakeCone(axis, 0, SINK + t, depth + 1).Shape()


def build():
    rc = 10 / math.sqrt(3)
    hexagon = face([(rc * math.cos(a), rc * math.sin(a), 0)
                    for a in (math.pi / 3 * i for i in range(6))])
    body = BRepPrimAPI_MakePrism(hexagon, gp_Vec(0, 0, HEIGHT)).Shape()
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -1), gp_Dir(0, 0, 1)), BORE,
                                     HEIGHT + 2).Shape()
    nut = boolean(BRepAlgoAPI_Cut, body, drill, "bore the nut")
    nut = boolean(BRepAlgoAPI_Fuse, nut, ridge(), "join the thread to the bore")
    for face_z, out in ((HEIGHT, 1), (0, -1)):
        nut = boolean(BRepAlgoAPI_Cut, nut, countersink(face_z, out), "countersink the bore")
    return nut
