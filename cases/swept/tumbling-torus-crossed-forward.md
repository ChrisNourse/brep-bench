+++
title = "The forward member of a crossed pair of torus sweeps"
tags = ["swept", "solid-sweep", "tumble", "torus", "regression"]
origin = "geomsolver 55e64186 tumbling-torus failure isolation; docs/tumbling-torus-regressions.md"

[volume]
value = 16.610999790500003
exact = "no closed form: cad-kernel and cadrs, built independently from this description, agree to 3e-9 (their mean)"

[area]
value = 79.33189624525
exact = "no closed form: cad-kernel and cadrs, built independently from this description, agree to 3.6e-9 (their mean)"
+++

The initial torus is centered at (3, 0, 2), with axis parallel to z, major radius 1 and tube radius
0.22. The major radius is the radius of the circle through the tube's centers. It is a ring torus,
including its interior.

Let A be the oriented line through (2, 0, 0) in direction (0, 0, 1). Define ℓ = 45°, α = 20° and h =
0.7071. Let B be the oriented line through q = (0, h cos ℓ, h sin ℓ), with unit direction u = (cos
α, sin α cos ℓ, sin α sin ℓ).

At roll t, first turn the initial torus by 0.7t about A, then turn that result by -1t about B. Both
angles use the same t; the second axis stays fixed in the world. Take the union of every occupied
position for **all real t from -100° to 100°**, including both end poses. This is the continuous
swept solid, not a finite union of sampled poses. Overlapped material is counted once; interior
envelope sheets are not part of the boundary.

One operand of the crossed union, intersection and difference. This case tests that operand by
itself.

No closed-form volume or area is asserted. The answer is the mean of two independently
implemented kernels that agree under the benchmark's rules.

**As a set:**

$$\bigcup_{t \in [-100^\circ,\,100^\circ]} R_B(-t)\,R_A(0.7\,t)\,T, \quad T =
\bigl\{\,\bigl(\sqrt{(x-3)^2 + y^2} - 1\bigr)^2 + (z-2)^2 \le 0.22^2\,\bigr\}$$
