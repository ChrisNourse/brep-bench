+++
title = "A wide cone leaning on its tip on a block, united"
tags = ["tangent", "boolean", "union", "cone", "planar", "apex", "point-contact", "conformance"]
origin = "brep-conformance 2.0.2: booleans/touching/cone-at-its-apex-or-along-a-line, where cad-kernel 0.26.0 and 0.28.1 refused 5 of the 8 cones standing aslant on their apex on a block, every one of them wider than 35°"

[volume]
value = 1628.2743338823082
exact = "20·20·4 + πR²H/3 = 1600 + 9π, R = H = 3: the two touch only at a point"
tex = '20\cdot 20\cdot 4 + \tfrac{\pi R^2 H}{3} = 1600 + 9\pi'

[area]
value = 1188.2602803257334
exact = "2(20·20 + 20·4 + 20·4) + πR√(R² + H²) + πR² = 1120 + 9π√2 + 9π"
tex = '2(20\cdot 20 + 20\cdot 4 + 20\cdot 4) + \pi R\sqrt{R^2 + H^2} + \pi R^2 = 1120 + 9\pi\sqrt2 + 9\pi'
+++

A block from (−10, −10, −4) to (10, 10, 0), united with a solid cone standing on its apex on the
middle of the block's top face. The cone's apex is at the origin and its base is a disk of
radius 3, 3 from the apex along its axis, which runs from the origin along (1, 0.3, 3): it leans
about 19.2° from +z, toward a bearing about 16.7° above +x.

The cone's half-angle is 45°, so its side leans at most about 64.2° from +z and never comes below
the block's top. The two solids touch at the origin and nowhere else: the union holds both whole,
joined at a single point.
