+++
title = "A plate drilled twice and cross-drilled along its length through both holes"
tags = ["boolean", "cut", "cylinder", "ssi", "hole", "conformance"]
origin = "brep-conformance 2.0.2: booleans/sequences/drilled-plates, where cad-kernel 0.26.0 and 0.28.1 refused 3 of 20: \"a cylinder has a hole in no piece\""

[volume]
value = 343.84232830881122
exact = "WDT − 2πa²T − πb²W + 2V, V = ∫ 4√(a² − y²)√(b² − (y − e)²) dy over [e − b, a] the part of a hole the bore crosses; W = 14, D = 8, T = 4, a = 5/4, b = 7/5, e = 1/2 (tanh-sinh quadrature, mpmath at 30 digits)"
tex = 'WDT - 2\pi a^2 T - \pi b^2 W + 2\int_{e - b}^{a} 4\sqrt{a^2 - y^2}\,\sqrt{b^2 - (y - e)^2}\,dy'

[area]
value = 501.59981053801799
exact = "2(WD − 2πa²) + 2(DT − πb²) + 2WT + 2(2πaT − A_h) + (2πbW − 2A_b), A_h = ∫ 2a√(b² − (a sin t − e)²) dt the part of a hole's wall inside the bore, A_b = ∫ 2b√(a² − (e + b sin u)²) du the part of the bore's wall inside a hole, each over the angles where the root is real"
tex = '2(WD - 2\pi a^2) + 2(DT - \pi b^2) + 2WT + 2(2\pi a T - A_h) + (2\pi b W - 2A_b)'
+++

A plate 14 by 8 by 4, from the origin to (14, 8, 4), drilled straight down through along z by two
holes of radius 1.25, centered at (3.5, 4) and (10.5, 4). Then cross-drill it along its length by
a bore of radius 1.4 on the line y = 4.5, z = 2, running right through from the end x = 0 to the
end x = 14 (if you cut it with a cylinder, make it run past both ends).

The bore is wider than the holes and its axis passes 0.5 beside theirs, so it crosses each hole
off center: it cuts through the hole's wall on the side toward +y and lies inside the hole's wall
on the other, and its own wall passes through both holes. It stays clear of the plate's top,
bottom and sides.

**As a set:**

$$\bigl([0,14]\times[0,8]\times[0,4]\bigr) \setminus \bigl\{ (x - 3.5)^2 + (y - 4)^2 < 1.25^2 \bigr\} \setminus \bigl\{ (x - 10.5)^2 + (y - 4)^2 < 1.25^2 \bigr\} \setminus \bigl\{ (y - 4.5)^2 + (z - 2)^2 < 1.4^2 \bigr\}$$
