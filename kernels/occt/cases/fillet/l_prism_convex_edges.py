"""An L-prism with every convex edge rounded and its inside edge left sharp. A prism from z = 0 to 5
on the hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7); round every edge but the concave
upright one at (3, 3) to radius 1, in one operation. At each end of the concave edge the ball,
unable to stand in its corner, swings round it on a quarter circle: the solid is every point of the
prism a ball of radius 1 inside it reaches."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakePolygon
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism
from OCP.gp import gp_Pnt, gp_Vec

from blend import edges_where, rounded

HEIGHT = 5
ROUND = 1
L = [(0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7)]


def build():
    outline = BRepBuilderAPI_MakePolygon()
    for x, y in L:
        outline.Add(gp_Pnt(x, y, 0))
    outline.Close()
    face = BRepBuilderAPI_MakeFace(outline.Wire(), True).Face()
    prism = BRepPrimAPI_MakePrism(face, gp_Vec(0, 0, HEIGHT)).Shape()
    # every edge but the concave upright, whose middle is (3, 3, 2.5)
    convex = edges_where(prism, lambda p: not (abs(p.X() - 3) < 1e-9 and abs(p.Y() - 3) < 1e-9))
    assert len(convex) == 17, f"{len(convex)} convex edges"
    # BRepFilletAPI_MakeFillet closes the corners at the concave edge's ends its own way, not as
    # the ball swinging round the edge: volume 177.3827, against 177.4239.
    return rounded(prism, ROUND, convex, "the L-prism's convex edges")
