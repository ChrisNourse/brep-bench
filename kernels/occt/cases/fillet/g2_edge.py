"""A block's edge blended curvature-continuously by a quartic. The box from the origin to
(20, 10, 10), the edge where its top meets its end x = 20 blended by the quartic Bézier, in every
plane y = c, through (17, c, 10), (18.5, c, 10), (20, c, 10), (20, c, 8.5) and (20, c, 7): tangent
to the top and the end each 3 from the edge, with no curvature where it meets them."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakePrism
from OCP.Geom import Geom_BezierCurve
from OCP.collections import Array1_gp_Pnt
from OCP.gp import gp_Pnt, gp_Vec

from bench import Refused


def build():
    # Workaround: OCCT's fillets have a circular section, and it has no curvature-continuous
    # blend. The same solid is the block less the corner outside the quartic: the quartic, closed
    # round the corner outside the block, swept along y past both ends.
    y = -1
    pts = [(17, y, 10), (18.5, y, 10), (20, y, 10), (20, y, 8.5), (20, y, 7)]
    poles = Array1_gp_Pnt(1, len(pts))
    for i, p in enumerate(pts):
        poles.SetValue(i + 1, gp_Pnt(*p))
    quartic = BRepBuilderAPI_MakeEdge(Geom_BezierCurve(poles)).Edge()
    wire = BRepBuilderAPI_MakeWire()
    wire.Add(quartic)
    corners = [(20, y, 7), (21, y, 7), (21, y, 11), (17, y, 11), (17, y, 10)]
    for a, b in zip(corners, corners[1:]):
        wire.Add(BRepBuilderAPI_MakeEdge(gp_Pnt(*a), gp_Pnt(*b)).Edge())
    corner = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(wire.Wire(), True).Face(),
                                   gp_Vec(0, 12, 0)).Shape()
    cut = BRepAlgoAPI_Cut(BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(20, 10, 10)).Shape(), corner)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut could not cut the corner away")
    return cut.Shape()
