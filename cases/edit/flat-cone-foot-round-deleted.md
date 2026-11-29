+++
title = "A flat cone's rounded foot, its round deleted"
tags = ["edit", "delete-face", "cone", "torus", "round", "conformance"]
origin = "brep-conformance 2.0.2: modify/delete-faces-of-turned-parts, where cad-kernel 0.26.0 and 0.28.1 refused 3 of 24: \"the cone face run on: a cone's parallel … has no radius\""

[volume]
value = 154.8543378831969
exact = "πR²H/3, R = 13/2, H = 7/2"
tex = '\tfrac{\pi R^2 H}{3},\quad R = \tfrac{13}{2},\ H = \tfrac72'

[area]
value = 283.48373350131163
exact = "πR² + πR√(R² + H²)"
tex = '\pi R^2 + \pi R\sqrt{R^2 + H^2}'
+++

A flat solid cone on the z axis: its base the disk of radius 6.5 at z = 0, its apex at (0, 0, 3.5).
Its side meets its base at only about 28.3°. The rim where they meet, the circle of radius 6.5 at
z = 0, is rounded to radius 0.15: the round is a piece of a torus whose tube has radius 0.15 about
the circle of radius 6.5 − 0.15(6.5 + √54.5)/3.5 ≈ 5.905 at z = 0.15, tangent to the base and to
the side.

Then edit it directly: delete the round. Deleting a face takes it out of the solid and closes the
gap it leaves with the faces round it, each run on along its own surface until they meet. The base
runs on outward and the side down until they meet again in the circle of radius 6.5 at z = 0.

The result is the cone as it was before its foot was rounded.
