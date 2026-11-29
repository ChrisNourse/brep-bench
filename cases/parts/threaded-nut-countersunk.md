+++
title = "An M6 hex nut with its thread, countersunk at both ends"
tags = ["parts", "thread", "helix", "screw", "cone", "boolean", "conformance"]
origin = "brep-conformance 2.0.2: parts/fasteners/hex-nut and thin-nut-on-a-fine-pitch, where cad-kernel 0.26.0 and 0.28.1 ran past 120 s on all 4, each in the cut that countersinks the threaded bore"

[volume]
value = 327.53313959836415
exact = "h(A − πR² + S) − 2C by level slices, each slice of the ridge covering w(ρ)/P of the circle at radius ρ: A = 50√3 the hexagon, R = 3, h = 5.2, S = ∫ 2πρ·w(ρ) dρ over [r₁, R] the ridge's slice; each countersink C = ∫ π(r(d)² − R²) dd over [0, (r₀ − R)/√3] + ∫ S(r₁, min(r(d), R)) dd over [0, (r₀ − r₁)/√3], r(d) = r₀ − d√3, r₀ = 3.24 (tanh-sinh quadrature, mpmath at 30 digits; OCCT and springrep agree with it to 7e-10)"
tex = 'h\,(A - \pi R^2 + S) - 2C,\quad S = \int_{r_1}^{R} 2\pi\rho\,w(\rho)\,d\rho,\quad w(\rho) = \tfrac14 + \tfrac{2}{\sqrt3}(\rho - r_1)'

[area]
value = 437.90037535048634
exact = "no closed form (the countersinks' cones meet the thread's helicoidal flanks): OCCT and springrep, built independently from this description, agree to 1.8e-9 (their mean)"
+++

A hex nut of the M6 coarse thread, on the z axis.

- **The nut:** the regular hexagon 10 across its flats, its corners 10/√3 from the axis on the x
  axis and every 60° round it, extruded from z = 0 to z = 5.2, bored through at radius 3.
- **The thread:** an internal thread of pitch 1, right-handed, of the metric basic profile, joined
  to the bore's wall. Its ridge stands inward from the wall to the minor radius
  r₁ = 3 − 5√3/16 ≈ 2.4587. In every half-plane through the axis its section is a trapezoid: at a
  radius ρ between r₁ and 3 it spans w(ρ) = 1/4 + (ρ − r₁)·2/√3 along the axis, from 1/4 at its
  crest to 7/8 at the wall, centered on the heights z = k + φ/2π for whole k, where φ is the
  half-plane's angle from +x toward +y. Its flanks lean 30° from square to the axis, 60° apart.
  The ridge fills the bore between the nut's faces, z = 0 to 5.2, and is cut off by them.
- **The countersinks:** both ends of the bore countersunk at 120°: the cone about the axis of
  half-angle 60° whose radius at the face is 3.24 is removed at each face, the top one opening
  upward from its apex on the axis at z = 5.2 − 3.24/√3, the bottom one opening downward from z =
  3.24/√3. Each cuts back the bore's rim and the ends of the ridge.
