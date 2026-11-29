+++
title = "A rib's end rounded on both edges to a hair under half its width"
tags = ["fillet", "cylinder", "planar", "sliver", "near-degenerate", "conformance"]
origin = "brep-conformance 2.0.2: fillets/rib-radius-just-under-half-width, where cad-kernel 0.26.0 and 0.28.1 refused 1 of 11: \"a plane's pieces do not close\""

[volume]
value = 151.4159269651016
exact = "wLh − 2(1 − π/4)r²h, w = 4, L = 8, h = 5, r = 2 − 5·10⁻⁸"
tex = 'wLh - 2\left(1 - \tfrac{\pi}{4}\right)r^2 h,\quad r = 2 - 5\cdot 10^{-8}'

[area]
value = 171.98229753654041
exact = "2(wL − 2(1 − π/4)r²) + 2(L − r)h + wh + (w − 2r)h + πrh"
tex = '2\left(wL - 2\left(1 - \tfrac{\pi}{4}\right)r^2\right) + 2(L - r)h + wh + (w - 2r)h + \pi r h'
+++

A rib, the block from the origin to (4, 8, 5): 4 wide, 8 long and 5 tall. Round the two upright
edges of its end face y = 8, the one at x = 0 and the one at x = 4, each to radius 1.99999995,
5·10⁻⁸ under half the rib's width.

Each round is a quarter of the upright cylinder of radius 1.99999995 about (1.99999995, 6.00000005)
or (2.00000005, 6.00000005), tangent to the rib's side and to its end. What is left of the end face
is a strip only 10⁻⁷ wide, from x = 1.99999995 to x = 2.00000005, between the two rounds, running
the rib's whole height.
