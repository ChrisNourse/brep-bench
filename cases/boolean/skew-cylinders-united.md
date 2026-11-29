+++
title = "Two equal cylinders crossing askew, united"
tags = ["boolean", "union", "cylinder", "ssi", "conformance"]
origin = "brep-conformance 2.0.2: booleans/overlap/cylinders-crossing, where cad-kernel 0.26.0 and 0.28.1 refused 2 of 40: \"a cylinder has a hole in no piece\""

[volume]
value = 8611.242298419767
exact = "no closed form (two cylinders crossing askew bound their common part): OCCT and springrep, built independently from this description, agree to 1.1e-10 (their mean)"

[area]
value = 2677.0046350628654
exact = "no closed form (patches of two cylinders bounded by their curves of intersection): OCCT and springrep, built independently from this description, agree to 1.7e-10 (their mean)"
+++

Two solid cylinders of radius 7.5 and length 30, united. The first stands on the z axis, from
z = −15 to z = 15. The second's axis starts at (−10, −8, 5) and runs 30 along the direction
(6, 3, −1), to about (16.54, 5.27, 0.58): askew to the first, about 8.5° below level and passing
about 2.68 beside the z axis.

Both of the second's ends lie well outside the first, more than 10 from the z axis, and the second
stays within z = −7 and z = 13, so neither cylinder's end reaches the other: the two meet only wall
to wall.
