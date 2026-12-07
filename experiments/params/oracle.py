"""The closed form of offset/blind-bored-block-grown-past-its-bore over its whole parameter space.

The block [-L/2, L/2] x [-W/2, W/2] x [0, H], its twelve edges rounded to radius s, with a blind
bore of diameter D down its z axis from the top, `depth` deep, grown by g: the set
((box rounded to s) minus {rho <= D/2, z >= H - depth}) (+) B_g.

Outside the bore's column the solid is the rounded box grown, a box rounded to s + g (Steiner).
Over the column (rho <= r) it is, at each rho, everything up to the highest of
  T(rho) = H + sqrt(g^2 - (r - rho)^2)   within g of the rim, where r - rho <= g, and
  F      = H - depth + g                 within g of the floor,
so the volume taken from the grown box there is a solid of revolution of height H + g - max(T, F),
and the surface over the mouth is a flat disc at F, perhaps a wall at rho = r - g, and a piece of
the torus of radius g about the rim.  Valid while the rim lies on the top's flat
(r < min(L, W)/2 - s) and the floor is not the bottom (0 < depth < H).
"""
from math import asin, cos, pi, sqrt

NAMES = ("length", "width", "height", "diameter", "depth", "growth", "fillet")
DEFAULT = dict(length=20.0, width=20.0, height=10.0, diameter=6.0, depth=8.0, growth=4.0,
               fillet=0.0)


def domain(p):
    """Why `p` is outside the case's parameter space, or None."""
    L, W, H, D, h, g, s = (p[k] for k in NAMES)
    r = D / 2
    if min(L, W, H) <= 0:
        return "the block has no volume"
    if not 0 <= s < min(L, W, H) / 2:
        return "the fillet must be under half the block's least side"
    if not 0 < r < min(L, W) / 2 - s:
        return "the bore's rim must lie inside the flat of the top"
    if not 0 < h < H:
        return "the bore must be blind: 0 < depth < height"
    if g <= 0:
        return "the growth must be positive"
    return None


def crossing(p):
    """u1, how far in from the rim the torus runs before the floor's plane (or the hole) takes over."""
    r, h, g = p["diameter"] / 2, p["depth"], p["growth"]
    uc = g if h >= g else sqrt(2 * g * h - h * h)
    return min(r, uc)


def regime(p):
    r, h, g = p["diameter"] / 2, p["depth"], p["growth"]
    u1 = crossing(p)
    if g < r:
        return "open" if h > g else "capped"
    return "dimple" if u1 >= r else "flat-dimple"


def measures(p):
    L, W, H, D, h, g, s = (p[k] for k in NAMES)
    r = D / 2
    a, b, c, R = L - 2 * s, W - 2 * s, H - 2 * s, s + g
    v0 = a * b * c + 2 * R * (a * b + b * c + c * a) + pi * R * R * (a + b + c) + 4 * pi * R ** 3 / 3
    a0 = 2 * (a * b + b * c + c * a) + 2 * pi * R * (a + b + c) + 4 * pi * R * R
    u1 = crossing(p)
    rho1 = r - u1
    q1 = sqrt(max(g * g - u1 * u1, 0.0))
    th1 = asin(min(u1 / g, 1.0))
    torus_v = 2 * pi * (g * (r * u1 - u1 * u1 / 2) - r * (u1 * q1 + g * g * th1) / 2
                        - (q1 ** 3 - g ** 3) / 3)
    torus_a = 2 * pi * g * (r * th1 - g * (1 - cos(th1)))
    wall = 2 * pi * (r - g) * (h - g) if (h > g and r > g) else 0.0
    volume = v0 - pi * rho1 * rho1 * h - torus_v
    area = a0 - pi * r * r + pi * rho1 * rho1 + torus_a + wall
    return {"volume": volume, "area": area}


if __name__ == "__main__":
    m = measures(DEFAULT)
    print(regime(DEFAULT), m)
    assert abs(m["volume"] - 13175.698418612252) < 1e-9 and abs(m["area"] - 3059.3310498558026) < 1e-9
