"""A plate drilled twice and cross-drilled along its length through both holes. A plate from the
origin to (14, 8, 4), drilled down through along z by two holes of radius 1.25 at (3.5, 4) and
(10.5, 4), then cross-drilled along x by a bore of radius 1.4 on y = 4.5, z = 2, end to end."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

LENGTH, WIDTH, THICKNESS = 14, 8, 4


def cut(solid, tool, what):
    result = BRepAlgoAPI_Cut(solid, tool)
    if not result.IsDone():
        raise Refused(f"BRepAlgoAPI_Cut could not cut {what}")
    return result.Shape()


def build():
    plate = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(LENGTH, WIDTH, THICKNESS)).Shape()
    for x in (3.5, 10.5):
        drill = BRepPrimAPI_MakeCylinder(
            gp_Ax2(gp_Pnt(x, 4, -1), gp_Dir(0, 0, 1)), 1.25, THICKNESS + 2).Shape()
        plate = cut(plate, drill, f"the hole at x = {x}")
    bore = BRepPrimAPI_MakeCylinder(
        gp_Ax2(gp_Pnt(-1, 4.5, 2), gp_Dir(1, 0, 0)), 1.4, LENGTH + 2).Shape()
    return cut(plate, bore, "the cross bore")
