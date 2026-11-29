"""A wide cone leaning on its tip on the top of a small ball, united. A cone whose apex is at the
origin and whose base, of radius 5, is 8 along its axis (1, −0.3, 6), united with the ball of
radius 2 about (0, 0, −2), whose top the apex stands on."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeSphere
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

BALL = 2
RADIUS = 5
LENGTH = 8


def build():
    cone = BRepPrimAPI_MakeCone(gp_Ax2(gp_Pnt(0, 0, 0), gp_Dir(1, -0.3, 6)), 0, RADIUS, LENGTH).Shape()
    ball = BRepPrimAPI_MakeSphere(gp_Pnt(0, 0, -BALL), BALL).Shape()
    fuse = BRepAlgoAPI_Fuse(cone, ball)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the cone and the ball")
    return fuse.Shape()
