+++
title = "An L-prism with every convex edge rounded and its inside edge left sharp"
tags = ["fillet", "corner", "concave", "torus", "sphere", "conformance"]
origin = "brep-conformance 2.0.2: fillets/l-prism-convex-edges, which cad-kernel 0.26.0 refused on all 20"

[volume]
value = 177.42388661871328
exact = "V_A + V_B − V_C − (1 − π/4)((h − 2r)r² + 4r³/3) + 2(1 − π/4)(5/3 − π/2)r³, V_X = xyz + 2(xy + yz + zx)r + π(x + y + z)r² + 4πr³/3 for X the box x by y by z swelled by r (Steiner); A, B, C the arm along x, the arm along y and their common square column, each shrunk by r: 7 × 1 × 3, 1 × 5 × 3, 1 × 1 × 3; h = 5, r = 1"
tex = 'V_A + V_B - V_C - \left(1 - \tfrac{\pi}{4}\right)\left((h - 2r)r^2 + \tfrac43 r^3\right) + 2\left(1 - \tfrac{\pi}{4}\right)\left(\tfrac53 - \tfrac{\pi}{2}\right)r^3,\quad V_X = xyz + 2(xy + yz + zx)r + \pi(x + y + z)r^2 + \tfrac43\pi r^3'

[area]
value = 198.60735976900786
exact = "S_A + S_B − S_C − (1 − π/4)(2(h − 2r)r + 4r²) − 2((2 − π/2)(π/2 − 1) − (1 − π/4))r², S_X = 2(xy + yz + zx) + 2π(x + y + z)r + 4πr² (the volume's derivative in r)"
tex = 'S_A + S_B - S_C - \left(1 - \tfrac{\pi}{4}\right)\left(2(h - 2r)r + 4r^2\right) - 2\left(\left(2 - \tfrac{\pi}{2}\right)\left(\tfrac{\pi}{2} - 1\right) - \left(1 - \tfrac{\pi}{4}\right)\right)r^2,\quad S_X = 2(xy + yz + zx) + 2\pi(x + y + z)r + 4\pi r^2'
+++

A prism 5 high, from z = 0 to z = 5, on the L-shaped hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3, 7),
(0, 7): an arm 9 by 3 along x and an arm 3 by 7 along y. Its one concave edge is the upright edge
from (3, 3, 0) to (3, 3, 5). Round every other edge to radius 1 in one operation, the five convex
upright edges and the six edges of the top and the six of the bottom, and leave the concave edge
sharp.

At each end of the concave edge two convex rounds, along the top (or bottom) edges on y = 3 and on
x = 3, meet the sharp concave edge: three edges meet there and not every one is rounded. The
corner is the one a ball makes. The solid is every point of the prism that a ball of radius 1
lying inside the prism reaches. Away from the concave edge's ends that is the two arms, each with
every edge rounded, united. Where a top or bottom round reaches the concave edge, the balls whose
centers lie within 1 of the edge's line can no longer stand in its corner, and they swing round it
on a quarter circle of radius 1: the surface joining the two rounds there is a quarter of a horn
torus, of major and minor radius 1, about the concave edge's line, its tube's center circle at
z = 4 (or z = 1).

**As a set:**

$$(P \ominus B_1) \oplus B_1,\quad P = \mathrm{poly}\bigl((0,0), (9,0), (9,3), (3,3), (3,7), (0,7)\bigr) \times [0, 5]$$
