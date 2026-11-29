+++
title = "An M8 thread joined to its shank, its crest lying on the plain shank across the runout"
tags = ["boolean", "union", "thread", "helix", "screw", "cone", "coincident", "conformance"]
origin = "brep-conformance 2.0.2: booleans/coincident/thread-crest-on-a-shank-across-where-it-runs-out, which cad-kernel 0.26.0 and 0.28.1 refused: \"a piece of a cylinder touches a blend … along no face of either\""

[volume]
value = 810.74684473554427
exact = "the shank turned, π·4²·7.5 + the runout's frustum πh(a² + ab + b²)/3 + πr₁²·7.5 ≈ 769.2436, plus the ridge outside the core by level slices, each covering w(ρ)/P of the circle at radius ρ: ∫ S(c(z), 4) dz over [6.25, 15.625] ≈ 41.5032, S(a, b) = ∫ 2πρ·w(ρ)/P dρ over [a, b], c(z) the core's radius (nothing below z = 7.5, where the ridge lies inside the plain shank; tanh-sinh quadrature, mpmath at 30 digits; OCCT and springrep agree with it to 3e-10)"
tex = 'V_{\text{shank}} + \int_{6.25}^{15.625} S\bigl(c(z),\ 4\bigr)\,dz,\quad S(a, b) = \int_a^b 2\pi\rho\,\tfrac{w(\rho)}{P}\,d\rho'

[area]
value = 616.3621839695513
exact = "no closed form (the thread's helicoidal flanks meet the runout's cone): OCCT and springrep, built independently from this description, agree to 7.3e-10 (their mean)"
+++

A shank on the z axis and its external thread of the M8 coarse pitch, 1.25, right-handed, of the
metric basic profile, united.

- **The shank** is turned about the z axis from the outline, in the half-plane y = 0, through
  (0, 0), (4, 0), (4, 7.5), (r₁, 10.625), (r₁, 18.125) and (0, 18.125), where
  r₁ = 4 − 5√3·1.25/16 ≈ 3.3234 is the thread's minor radius: plain at the major radius 4 up to
  z = 7.5, then its core runs out in a cone down to the minor radius over 2.5 pitches, then the
  core to the flat end.
- **The thread's ridge** stands out from the minor radius to the major radius 4. In every
  half-plane through the axis its section is a trapezoid: at a radius ρ between r₁ and 4 it spans
  w(ρ) = 1.25/8 + (4 − ρ)·2/√3 along the axis, its crest flat 1.25/8 wide on the radius 4,
  centered on the heights z = 1.25(k + φ/2π) for whole k, where φ is the half-plane's angle from
  +x toward +y. It runs from z = 6.25 to z = 15.625, cut square at both: it starts a pitch below
  the runout, where it lies wholly inside the plain shank with its crest on the shank's wall, and
  ends 5 pitches above the runout's start, beyond its end.

Over the turn below z = 7.5 the ridge's crest lies on the shank's cylinder, a helical strip of the
one surface on the other; the union is the shank with the thread growing out of it over the runout.
