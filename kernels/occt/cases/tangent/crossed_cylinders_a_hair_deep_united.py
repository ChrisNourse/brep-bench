"""Two crossed cylinders overlapping by a hair, united. The cylinder of radius 2 along the x axis,
from x = −13 to 13, and the cylinder of radius 5.5 parallel to the y axis, from y = −13 to 13, its
axis on x = 0, z = 7.499995, overlapping to a depth of 5·10⁻⁶."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

HALF = 13


def build():
    along_x = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(-HALF, 0, 0), gp_Dir(1, 0, 0)), 2, 2 * HALF).Shape()
    along_y = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, -HALF, 7.5 - 5e-6), gp_Dir(0, 1, 0)), 5.5, 2 * HALF).Shape()
    fuse = BRepAlgoAPI_Fuse(along_x, along_y)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the two cylinders")
    return fuse.Shape()
