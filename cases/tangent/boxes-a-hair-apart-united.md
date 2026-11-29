+++
title = "A block united with a copy whose faces stand a hair off its own"
tags = ["tangent", "boolean", "union", "planar", "near-degenerate", "sliver", "conformance"]
origin = "brep-conformance 2.0.2: booleans/tolerance/box-faces-a-hair-apart, which cad-kernel 0.26.0 refused on 21 of 40 and got wrong on 2"

[volume]
value = 240.0006294000443
exact = "V_A + V_B − V_{A∩B}, each a product of its three sides: 240 + (10 + 1.1·10⁻⁶)(6 − 2.1·10⁻⁷)(4 + 1.005·10⁻⁵) − 10(6 − 2.1·10⁻⁷)·4"
tex = 'V_A + V_B - V_{A\cap B}'

[area]
value = 248.00034360001743
exact = "each box's faces less the part of each that lies inside the other: A's faces z = 0 and z = 4 lie inside B over 10·(6 − ε) each, and x = 0 and x = 10 over (6 − ε)·4 each; B's faces y = 2·10⁻⁷ and y = 6 − 10⁻⁸ lie inside A over 10·4 each; ε = 2.1·10⁻⁷"
tex = 'S_A + S_B - 2\cdot 10(6 - \epsilon) - 2(6 - \epsilon)\cdot 4 - 2\cdot 10\cdot 4,\quad \epsilon = 2.1\cdot 10^{-7}'
+++

Two blocks, united. The first runs from the origin to (10, 6, 4). The second is a copy of it with
each face moved by a hair, some out and some in, from 10⁻⁸ to 10⁻⁵: it runs from
(−10⁻⁷, 2·10⁻⁷, −10⁻⁵) to (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸).

No face of one lies on a face of the other. Each pair of parallel faces stands apart by less than
the thickness a kernel's tolerance commonly allows, so a kernel that reads them as one face must
still give back one closed solid: the first block with slabs between 10⁻⁸ and 10⁻⁵ thick added on
four of its sides, and slivers of the second block's faces inside it.

**As a set:**

$$\bigl([0, 10]\times[0, 6]\times[0, 4]\bigr) \cup \bigl([-10^{-7},\ 10 + 10^{-6}]\times[2\cdot 10^{-7},\ 6 - 10^{-8}]\times[-10^{-5},\ 4 + 5\cdot 10^{-8}]\bigr)$$
