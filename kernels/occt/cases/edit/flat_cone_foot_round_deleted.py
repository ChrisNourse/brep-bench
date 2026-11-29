"""A flat cone's rounded foot, its round deleted. The cone on the z axis from the disk of radius 6.5
at z = 0 to its apex at (0, 0, 3.5), with the rim where its side meets its base rounded to radius
0.15. Then edit it directly: delete the round; the base runs on outward and the side down until they
meet again in the circle of radius 6.5 at z = 0.

The result is the cone as it was before its foot was rounded."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone
from OCP.TopAbs import TopAbs_FACE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from blend import edges_where, rounded
from edit import deleted, on_circle


def nearest_face(solid, point):
    """The face of `solid` nearest `point`."""
    vertex = BRepBuilderAPI_MakeVertex(gp_Pnt(*point)).Vertex()
    best = None
    faces = TopExp_Explorer(solid, TopAbs_FACE)
    while faces.More():
        face = TopoDS.Face(faces.Current())
        gap = BRepExtrema_DistShapeShape(vertex, face)
        gap.Perform()
        if best is None or gap.Value() < best[0]:
            best = (gap.Value(), face)
        faces.Next()
    return best[1]


def build():
    solid = BRepPrimAPI_MakeCone(6.5, 0, 3.5).Shape()
    solid = rounded(solid, 0.15, edges_where(solid, on_circle((0, 0, 0), 6.5)), "the cone's foot")
    # a point on the round, halfway round its arc from the base to the side
    return deleted(solid, [nearest_face(solid, (6.0504881217758575, 0, 0.11332984693411374))])
