+++
title = "A bottle cap knurled outside and threaded inside"
tags = ["parts", "thread", "helix", "screw", "knurl", "boolean", "conformance"]
origin = "brep-conformance 2.0.2: parts/molded/bottle-cap, where cad-kernel 0.26.0 and 0.28.1 ran past 120 s joining its thread to the knurled shell (here, without the suite's rounds, seal and tamper band, past 60 s)"

[volume]
value = 2043.0775142907725
exact = "πR²t + π(R² − r²)(h − t) the shell, plus 90·a·9.2 the knurl, a = the tooth's quadrilateral by the shoelace formula less the circular segment R²(θ − sin θ)/2 under it, θ = π/90, plus 6.8·S the thread, S = ∫ 2πρ·w(ρ)/P dρ over [r − 1.05, r] its level slice; R = 14.75, r = 13.85, h = 11.6, t = 1.2, P = 2.7 (tanh-sinh quadrature, mpmath at 30 digits)"
tex = '\pi R^2 t + \pi(R^2 - r^2)(h - t) + 90\cdot 9.2\,a + 6.8\int_{r - 1.05}^{r} 2\pi\rho\,\tfrac{w(\rho)}{P}\,d\rho'

[area]
value = 4019.1804970049643
exact = "no closed form (the thread's helicoidal flanks cut square at its ends): OCCT and springrep, built independently from this description, agree to 2.6e-10 (their mean); their volumes agree with the closed form to 1.3e-9"
+++

A bottle cap on the z axis, its panel on top, open below.

- **The shell:** a disk of radius 14.75 from z = 10.4 to z = 11.6, the panel, and under it a skirt,
  the tube from radius 13.85 to 14.75 from z = 0 to z = 10.4. Its corners are left sharp.
- **The knurl:** 90 flat-topped teeth round the skirt's outside, from z = 1 to z = 10.2. In every
  level slice, the n-th tooth (n = 0 … 89, θ = 4° the pitch) is the quadrilateral through the
  points at radius 14.75 and angle (n + 1/2)θ, at radius 15.05 and angle (n + 5/8)θ, at radius 15.05
  and angle (n + 7/8)θ, and at radius 14.75 and angle (n + 1)θ, the angles from +x toward +y,
  outside the skirt's circle: each stands on half the pitch, the skirt's circle bare on the other
  half.
- **The thread:** an internal thread of pitch 2.7, right-handed, joined to the skirt's inside. Its
  ridge stands inward from the wall at radius 13.85 to its crest at radius 12.8. In every
  half-plane through the axis its section is a trapezoid: at a radius ρ between 12.8 and 13.85 it
  spans w(ρ) = 0.675 + (ρ − 12.8)·2/√3 along the axis, centered on the heights z = 2 + 2.7(k + φ/2π)
  for whole k, where φ is the half-plane's angle from +x toward +y. It runs from z = 2 to z = 8.8,
  cut square at both.
