"""A block with a deep blind bore grown by 4, past the bore's radius. The block from (−10, −10, 0)
to (10, 10, 10) with a blind bore of radius 3 down its z axis from the top, 8 deep, to a flat
floor at z = 2, grown by 4: the bore fills, and its mouth leaves a dimple in the grown top.

Parameterized (a prototype): the block's length, width and height, the round on its twelve edges,
the bore's diameter and depth, and the growth, each from BREP_BENCH_PARAMS where it is given."""
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from offset import less, offset
from params import param

LENGTH = param("length", 20)
WIDTH = param("width", 20)
HEIGHT = param("height", 10)
FILLET = param("fillet", 0)
BORE_RADIUS = param("diameter", 6) / 2
DEPTH = param("depth", 8)
GROWTH = param("growth", 4)


def build():
    block = BRepPrimAPI_MakeBox(gp_Pnt(-LENGTH / 2, -WIDTH / 2, 0),
                                gp_Pnt(LENGTH / 2, WIDTH / 2, HEIGHT)).Shape()
    if FILLET > 0:
        rounds = BRepFilletAPI_MakeFillet(block)
        edges = TopExp_Explorer(block, TopAbs_EDGE)
        while edges.More():
            rounds.Add(FILLET, TopoDS.Edge(edges.Current()))
            edges.Next()
        rounds.Build()
        if not rounds.IsDone():
            raise Refused("BRepFilletAPI_MakeFillet could not round the block's edges")
        block = rounds.Shape()
    floor = HEIGHT - DEPTH
    # The drill runs from the floor to 1 past the top.
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, floor), gp.DZ_s()), BORE_RADIUS,
                                     DEPTH + 1).Shape()
    # BRepOffsetAPI_MakeOffsetShape reports itself done but makes no shape (a null one), as for
    # offset/drilled-plate-grown-past-its-hole, where a face it moves vanishes; `offset` refuses it.
    return offset(less(block, drill, "the bore"), GROWTH)
