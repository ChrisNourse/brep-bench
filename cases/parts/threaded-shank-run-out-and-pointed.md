+++
title = "An M6 screw's threaded shank, its thread run out and its end pointed"
tags = ["parts", "thread", "helix", "screw", "cone", "boolean", "conformance"]
origin = "brep-conformance 2.0.2: parts/fasteners/hex-head-screw, socket-screw-with-a-plain-shank and socket-screw-threaded-to-the-head, where cad-kernel 0.26.0 and 0.28.1 refused all 6 in the join of the thread to the shank"

[volume]
value = 373.25454719322471
exact = "the shank turned, π·3²·0.5 + three frusta (the runout, the core, the point) by πh(a² + ab + b²)/3 ≈ 319.4334, plus the ridge outside the core and inside the point's cone by level slices, each covering w(ρ)/P of the circle at radius ρ: ∫ S(c(z), min(3, r₁ − 0.2 + 16 − z)) dz over [0.5, 16] ≈ 53.8211, S(a, b) = ∫ 2πρ·w(ρ) dρ over [a, b], c(z) the core's radius (tanh-sinh quadrature, mpmath at 30 digits; OCCT and springrep agree with it to 1.2e-9)"
tex = 'V_{\text{shank}} + \int_{1/2}^{16} S\bigl(c(z),\ \min(3,\ r_1 - 0.2 + 16 - z)\bigr)\,dz,\quad S(a, b) = \int_a^b 2\pi\rho\,w(\rho)\,d\rho'

[area]
value = 469.3151356699472
exact = "no closed form (the thread's helicoidal flanks meet the runout's cone and the point's): OCCT and springrep, built independently from this description, agree to 2.7e-9 (their mean)"
+++

The shank of an M6 screw 16 long, on the z axis from z = 0 (where its head would be) to its point at
z = 16, with an external thread of pitch 1, right-handed, of the metric basic profile.

- **The shank** is turned about the z axis from the outline, in the half-plane y = 0, through
  (0, 0), (3, 0), (3, 0.5), (r₁, 3), (r₁, 16 − 0.2), (r₁ − 0.2, 16) and (0, 16), where
  r₁ = 3 − 5√3/16 ≈ 2.4587 is the thread's minor radius: plain at the major radius 3 up to z = 0.5,
  then its core runs out in a cone down to the minor radius over 2.5 pitches, to z = 3, then the
  core at the minor radius, and at the end a 45° point from radius r₁ down to r₁ − 0.2 at the end
  face.
- **The thread's ridge** stands out from the core to the major radius 3. In every half-plane through
  the axis its section is a trapezoid: at a radius ρ between r₁ and 3 it spans
  w(ρ) = 1/8 + (3 − ρ)·2/√3 along the axis, from 1/8 at its crest to 3/4 at the core, centered on
  the heights z = k + 1/2 + φ/2π for whole k, where φ is the half-plane's angle from +x toward +y.
  Its flanks lean 30° from square to the axis. The ridge runs from z = 0.5, where the runout starts
  (below that it lies inside the plain shank), to the point, where it is cut off by the point's
  cone: the cone through (r₁ − 0.2, 16) at 45°, every point of the ridge farther from the axis than
  r₁ − 0.2 + (16 − z) removed.

The screw's shank is the shank and the ridge united: the thread grows out of the shank over the
runout, full depth from z = 3, and is chamfered away at the point.
