"""A coil united with a leaning rod that crosses it. The disk of radius 0.5 about (7, 0, 0.75) in
the plane y = 0, carried along two right-handed turns of the screw about the z axis that rises 2.5
a turn, united with the cylinder of radius 2 whose axis runs 15 from (2.5, −6.5, 0.5) along
(−1, 2.5, 1)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakeWire
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.TopAbs import TopAbs_FACE
from OCP.gp import gp_Ax2, gp_Circ, gp_Dir, gp_Pnt

from bench import Refused
from sweep import found, moved, piped, thread_path, threaded_motion

PITCH = 2.5
TURNS = 2
SPAN = 180  # degrees swept at a time: OCCT's Booleans find nothing on a sheet wound round once


def fused(a, b, what):
    fuse = BRepAlgoAPI_Fuse(a, b)
    if not fuse.IsDone():
        raise Refused(f"BRepAlgoAPI_Fuse could not join {what}")
    return fuse.Shape()


def build():
    circle = gp_Circ(gp_Ax2(gp_Pnt(7, 0, 0.75), gp_Dir(0, 1, 0)), 0.5)
    disk = BRepBuilderAPI_MakeFace(
        BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(circle).Edge()).Wire()).Face()
    # the coil, half a turn at a time: the disk carried by the frame riding the screw's path
    # (its binormal the z axis), each piece from where the last stopped
    coil = None
    for k in range(360 * TURNS // SPAN):
        a, b = k * SPAN, (k + 1) * SPAN
        at_a, at_b = (found(moved(disk, threaded_motion(PITCH, 0, 0, d)), TopAbs_FACE) for d in (a, b))
        piece = piped(thread_path(PITCH, 0, a, b), at_a, at_b)
        coil = piece if coil is None else fused(coil, piece, "the coil's pieces")
    rod = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(2.5, -6.5, 0.5), gp_Dir(-1, 2.5, 1)), 2, 15).Shape()
    return fused(coil, rod, "the coil and the rod")
