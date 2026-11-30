"""#3DBenchy tumbled along a spline. The solid the boat of integration/benchy fills as it rolls by
360°·t, pitches by 180°·t and yaws by 90°·t about lines through o = (0, 0, 15) fixed in space, in
that order, while o is carried along the cubic Bézier curve through the control points (0, 0, 15),
(80, 0, 15), (120, 80, 75) and (200, 80, 75), as t runs from 0 to 1. The boat is given: read from
cases/integration/benchy.step.gz, not built."""
from bench import Refused


def build():
    # The boat itself would come in through STEPControl_Reader, as a supplier's part does. What
    # follows it cannot: the boat turns about three axes at three rates at once while it slides
    # along a curve, so the axis it turns about swings from instant to instant. OCCT's sweeps slide
    # (BRepPrimAPI_MakePrism), turn about one axis (BRepPrimAPI_MakeRevol) or carry a profile along
    # a path under a law of its trihedron (BRepOffsetAPI_MakePipe, MakePipeShell): none sweeps a
    # solid, and none of their laws is this tumble. The boundary is the envelope of each of the
    # boat's 1385 faces under the motion, which occt has no operation to find.
    raise Refused("occt has no sweep of a solid: it slides, turns about one axis, or carries a "
                  "profile along a path with a trihedron law, none of which is this tumble along "
                  "a spline; the boundary is the envelope of the tumbling boat's faces, which occt "
                  "has no operation to find")
