"""Two equal cylinders crossing askew, united. The cylinder of radius 7.5 on the z axis from
z = −15 to 15, and the cylinder of radius 7.5 whose axis runs 30 from (−10, −8, 5) along
(6, 3, −1)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

RADIUS = 7.5
LENGTH = 30


def build():
    upright = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, 0, -15), gp_Dir(0, 0, 1)), RADIUS, LENGTH).Shape()
    askew = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(-10, -8, 5), gp_Dir(6, 3, -1)), RADIUS, LENGTH).Shape()
    fuse = BRepAlgoAPI_Fuse(upright, askew)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the two cylinders")
    return fuse.Shape()
