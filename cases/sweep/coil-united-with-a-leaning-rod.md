+++
title = "A coil united with a leaning rod that crosses it"
tags = ["sweep", "helix", "boolean", "union", "cylinder", "conformance"]
origin = "brep-conformance 2.0.2: constructions/helical-sweep, where cad-kernel 0.26.0 and 0.28.1 refused 4 of 30: \"a blend has a hole in no piece\""

[volume]
value = 255.25976710721136
exact = "no closed form (the rod's wall meets the coil's): OCCT and springrep, built independently from this description, agree to 1.7e-10 (their mean). The coil alone is θAρ = 4π·(π/4)·7 ≈ 69.0872 by Pappus for a screw, and the rod 60π"

[area]
value = 477.0248206533736
exact = "no closed form: OCCT and springrep, built independently from this description, agree to 2.6e-11 (their mean)"
+++

A coil: the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0, carried along a screw about
the z axis, turning right-handed (from +x toward +y) through two whole turns and rising 2.5 each
turn, so that it stays in the half-plane through the z axis it starts in at every moment of the
turn. The coil is a tube of round section 0.5 in radius wound twice round the z axis at radius 7,
from the disk at the start to the same disk raised 5, its flat ends. Its turns stand 2.5 apart,
more than the tube is thick, so they never touch.

Unite it with a rod: the solid cylinder of radius 2 whose axis starts at (2.5, −6.5, 0.5) and runs
15 along (−1, 2.5, 1), leaning across the coil and through its turns.
