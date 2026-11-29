"""A rib's end rounded on both edges to a hair under half its width. The block from the origin to
(4, 8, 5); round the two upright edges of its end face y = 8 to radius 1.99999995, leaving a strip
10⁻⁷ wide of the end between the rounds."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.gp import gp_Pnt

from blend import edges_where, rounded


def build():
    rib = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(4, 8, 5)).Shape()
    # the end's upright edges: their middles at (0, 8, 2.5) and (4, 8, 2.5)
    ends = edges_where(rib, lambda p: abs(p.Y() - 8) < 1e-9 and abs(p.Z() - 2.5) < 1e-9)
    assert len(ends) == 2, f"{len(ends)} upright edges at the end"
    return rounded(rib, 2 - 5e-8, ends, "the end's upright edges")
