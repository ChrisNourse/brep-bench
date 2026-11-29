"""Two equal cylinders crossed with their axes a hair apart, their common part. The cylinder of
radius 3.5 along the x axis, from x = −7 to 7, and the one parallel to the y axis, from y = −7 to
7, its axis on x = 0, z = 0.0002."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

RADIUS = 3.5
HALF = 7
LIFT = 2e-4


def build():
    along_x = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(-HALF, 0, 0), gp_Dir(1, 0, 0)), RADIUS, 2 * HALF).Shape()
    along_y = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(0, -HALF, LIFT), gp_Dir(0, 1, 0)), RADIUS, 2 * HALF).Shape()
    common = BRepAlgoAPI_Common(along_x, along_y)
    if not common.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the two cylinders")
    return common.Shape()
