+++
title = "Two equal cylinders crossed with their axes a hair apart, their common part"
tags = ["tangent", "boolean", "common", "cylinder", "ssi", "near-degenerate", "steinmetz", "conformance"]
origin = "brep-conformance 2.0.2: booleans/degenerate/equal-cylinders-just-missing, which cad-kernel 0.26.0 and 0.28.1 refused on 6 of 24 and got wrong on 5"

[volume]
value = 228.66666348883531
exact = "∫ 4√(r² − z²)√(r² − (z − e)²) dz over [e − r, r], r = 7/2, e = 2·10⁻⁴ (tanh-sinh quadrature, mpmath at 30 digits); 16r³/3 = 228.6667 when e = 0"
tex = '\int_{e - r}^{r} 4\sqrt{r^2 - z^2}\,\sqrt{r^2 - (z - e)^2}\,dz,\quad r = \tfrac72,\ e = 2\cdot 10^{-4}'

[area]
value = 195.99999901204818
exact = "∫ 2r√(r² − (r sin t − e)²) dt + ∫ 2r√(r² − (e + r sin u)²) du, the part of each wall inside the other, over the angles where the root is real; 16r² = 196 when e = 0"
tex = '\int 2r\sqrt{r^2 - (r\sin t - e)^2}\,dt + \int 2r\sqrt{r^2 - (e + r\sin u)^2}\,du'
+++

Two solid cylinders of radius 3.5 and length 14 that cross at right angles, and their common part.
The first lies along the x axis, from x = −7 to x = 7. The second runs parallel to the y axis, from
y = −7 to y = 7, with its axis on the line x = 0, z = 0.0002, so that the two axes pass 2·10⁻⁴
apart instead of meeting.

With the axes meeting this would be the Steinmetz solid, whose walls meet in two ellipses that
cross each other at its top and bottom, (0, 0, ±3.5). Lifted by a hair, the walls' meeting no
longer crosses itself: near the top it passes on either side of the z axis about 0.075 apart in
x (2√(2er)), near the bottom about 0.075 apart in y, and there the two walls meet at well under a
degree.
