+++
title = "A cube tumbled through space"
tags = ["swept", "solid-sweep", "tumble", "general-motion", "polyhedron"]
origin = "geomsolver #721, box K3 (nested relative motions)"

[volume]
value = 11.099319388249999
exact = "no closed form: next.BREP and cadrs, built independently from this description, agree to 4.6e-10 (their mean)"

[area]
value = 35.165280050899995
exact = "no closed form: next.BREP and cadrs, built independently from this description, agree to 1.4e-9 (their mean)"
+++

The solid a cube fills as it tumbles: it turns about one axis while being watched from a frame that
turns about another.

The cube is the box from (2.4, −0.6, 1.4) to (3.6, 0.6, 2.6): edge 1.2, centered at (3, 0, 2).

It moves by two turns at once, both driven by one parameter t:

- it turns by t/4 about the vertical line through (2, 0, 0), right-handed (from +x toward +y);
- the frame it is seen from turns by t about the line through (0, 0.5, 0.5) parallel to the x axis,
  right-handed (from +y toward +z).

Seen from that frame, the cube's place at t is its place turned by t/4 about the first line and then
by −t about the second. Make the solid of everything the cube passes through, so seen, as t runs
from −75° to 75°.

No turn keeps any line of the cube fixed, and its silhouette changes from face to face as it
tumbles.

**As a set:**

$$\bigcup_{t \in [-75^\circ,\,75^\circ]} R_B(-t)\,R_A(\tfrac t4)\,T, \quad T =
[2.4,\,3.6]\times[-0.6,\,0.6]\times[1.4,\,2.6],\quad A,\ B \text{ the two lines above, in that
order}$$
