+++
title = "Two crossed cylinders overlapping by a hair, united"
tags = ["tangent", "boolean", "union", "cylinder", "ssi", "near-degenerate", "conformance"]
origin = "brep-conformance 2.0.2: booleans/tolerance/crossing-cylinders-overlapping-by-a-hair, which cad-kernel 0.26.0 and 0.28.1 refused on 17 of 30"

[volume]
value = 2797.5882580214504
exact = "π(r₁² + r₂²)ℓ − V, V = ∫ 4√(r₁² − z²)√(r₂² − (z − c)²) dz over [c − r₂, r₁] ≈ 2.605·10⁻¹⁰ their common part; r₁ = 2, r₂ = 11/2, c = 15/2 − 5·10⁻⁶, ℓ = 26 (the integral by tanh-sinh quadrature, mpmath at 30 digits)"
tex = '\pi(r_1^2 + r_2^2)\ell - \int_{c - r_2}^{r_1} 4\sqrt{r_1^2 - z^2}\,\sqrt{r_2^2 - (z - c)^2}\,dz'

[area]
value = 1440.4200232812831
exact = "2π(r₁ + r₂)ℓ + 2π(r₁² + r₂²) − A₁ − A₂, A₁ = ∫ 2r₁√(r₂² − (r₁ sin t − c)²) dt and A₂ = ∫ 2r₂√(r₁² − (c + r₂ sin u)²) du, each ≈ 1.042·10⁻⁴, the parts of each wall inside the other, over the angles where the root is real"
tex = '2\pi(r_1 + r_2)\ell + 2\pi(r_1^2 + r_2^2) - \int 2r_1\sqrt{r_2^2 - (r_1\sin t - c)^2}\,dt - \int 2r_2\sqrt{r_1^2 - (c + r_2\sin u)^2}\,du'
+++

Two solid cylinders, 26 long, that cross at right angles, united. The first has radius 2 and lies
along the x axis, from x = −13 to x = 13. The second has radius 5.5 and runs parallel to the y
axis, from y = −13 to y = 13, with its axis on the line x = 0, z = 7.499995: 5·10⁻⁶ nearer the
first's axis than the sum of their radii, so the two overlap to a depth of only 5·10⁻⁶ about the
point (0, 0, 2).

Their walls cross along one small closed curve round that point, nearly an ellipse about 0.015
across in x and 0.009 in y, where they meet at no more than about 0.13°. The union is one solid, the two
cylinders joined along that curve.
