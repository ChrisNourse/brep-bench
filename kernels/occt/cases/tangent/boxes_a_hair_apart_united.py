"""A block united with a copy whose faces stand a hair off its own. The block from the origin to
(10, 6, 4), united with the block from (−10⁻⁷, 2·10⁻⁷, −10⁻⁵) to (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.gp import gp_Pnt

from bench import Refused


def build():
    first = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(10, 6, 4)).Shape()
    second = BRepPrimAPI_MakeBox(gp_Pnt(-1e-7, 2e-7, -1e-5),
                                 gp_Pnt(10 + 1e-6, 6 - 1e-8, 4 + 5e-8)).Shape()
    fuse = BRepAlgoAPI_Fuse(first, second)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the two blocks")
    return fuse.Shape()
