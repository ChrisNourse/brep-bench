+++
title = "A block's edge blended curvature-continuously by a quartic"
tags = ["fillet", "g2", "bezier", "planar", "conformance"]
origin = "brep-conformance 2.0.2: fillets/g2-equal-area, g2-by-center-radius and g2-curving-most-at-the-middle, which cad-kernel 0.26.0 and 0.28.1 do not offer (24 cases)"

[volume]
value = 1991.0
exact = "20·10·10 − 10·(9/10): the region between the edge's corner and the quartic, 9/10 by Green's theorem (the quartic Bézier's area against its control polygon is exact)"
tex = '20\cdot 10\cdot 10 - 10\cdot\tfrac{9}{10} = 1991'

[area]
value = 989.54319439683527
exact = "1000 − 2·3·10 − 2·(9/10) + 10L, L = ∫₀¹ |B′(t)| dt ≈ 5.13431943968 the quartic's length (tanh-sinh quadrature, mpmath at 30 digits)"
tex = '1000 - 2\cdot 3\cdot 10 - 2\cdot\tfrac{9}{10} + 10\int_0^1 \lvert B^\prime(t)\rvert\,dt'
+++

A block, the box from the origin to (20, 10, 10). Blend the edge where its top, z = 10, meets its
end, x = 20, curvature-continuously: by a blend that meets the top and the end each 3 from the
edge, tangent to each and with no curvature where it meets them, so that it joins both faces with
continuous curvature (G2), not only tangent as a circular round does.

The blend's section, the same in every plane y = c, is the quartic Bézier curve whose control points
are (17, c, 10), (18.5, c, 10), (20, c, 10), (20, c, 8.5) and (20, c, 7): the contact on the top, the
point halfway from it to the edge, the edge's own point, the point halfway down the end, and the
contact on the end. Its first three control points lie on the top and its last three on the end,
which makes it tangent to each and gives it no curvature at either end; it curves most at its
middle, where its curvature is 1/√2. The blend is the surface the quartic sweeps along the edge,
from y = 0 to y = 10, and the corner outside it is removed.

The result is the block with that edge blended: its top now ends at x = 17, its end at z = 7, and
the faces y = 0 and y = 10 each lose the region between the corner and the quartic, of area 9/10.
