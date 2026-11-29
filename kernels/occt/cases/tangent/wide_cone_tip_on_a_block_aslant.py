"""A wide cone leaning on its tip on a block, united. The block from (−10, −10, −4) to (10, 10, 0),
united with a cone whose apex is at the origin, the middle of the block's top, and whose base, of
radius 3, is 3 along its axis (1, 0.3, 3)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCone
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

RADIUS = 3
LENGTH = 3


def build():
    block = BRepPrimAPI_MakeBox(gp_Pnt(-10, -10, -4), gp_Pnt(10, 10, 0)).Shape()
    cone = BRepPrimAPI_MakeCone(gp_Ax2(gp_Pnt(0, 0, 0), gp_Dir(1, 0.3, 3)), 0, RADIUS, LENGTH).Shape()
    fuse = BRepAlgoAPI_Fuse(block, cone)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the block and the cone")
    return fuse.Shape()
