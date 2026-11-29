+++
title = "A wide cone leaning on its tip on the top of a small ball, united"
tags = ["tangent", "boolean", "union", "cone", "sphere", "apex", "point-contact", "conformance"]
origin = "brep-conformance 2.0.2: booleans/touching/cone-at-its-apex-or-along-a-line, where cad-kernel 0.26.0 and 0.28.1 refused every cone standing on a ball (9 of 9)"

[volume]
value = 242.94983187761068
exact = "πR²H/3 + 4πr³/3 = 200π/3 + 32π/3 = 232π/3, R = 5, H = 8, r = 2: the two touch only at a point"
tex = '\tfrac{\pi R^2 H}{3} + \tfrac43\pi r^3 = \tfrac{232\pi}{3}'

[area]
value = 276.99392789005026
exact = "πR√(R² + H²) + πR² + 4πr² = 5π√89 + 25π + 16π"
tex = '\pi R\sqrt{R^2 + H^2} + \pi R^2 + 4\pi r^2 = 5\pi\sqrt{89} + 41\pi'
+++

A solid cone united with a ball. The cone's apex is at the origin and its base is a disk of
radius 5, 8 from the apex along its axis, which runs from the origin along (1, −0.3, 6): it leans
about 9.87° from +z, toward a bearing about 16.7° below +x. The ball has radius 2 and is centered
at (0, 0, −2), so that its top is at the origin, where the cone's apex stands on it.

The cone's half-angle is arctan(5/8) ≈ 32.0°, so its side leans at most about 41.9° from +z and
never comes below the plane z = 0, which is tangent to the ball at the origin. The two solids
touch at the origin and nowhere else: the union holds both whole, joined at a single point.
