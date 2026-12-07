"""Checks oracle.py two ways that owe nothing to its derivation:
1. the volume over the bore's column by brute force: a fine (rho, z) grid, each point in the solid
   where its distance to the bored block's half-section is at most g (the column is axisymmetric);
2. the area as d(volume)/d(growth), Steiner's identity for a body grown, by central differences."""
import random
import sys
from math import pi, hypot

from oracle import DEFAULT, NAMES, domain, measures, regime


def dist_section(rho, z, r, f, c):
    """Distance from (rho, z) to the half-section {0<=z<=c} minus {rho<r, z>f}, near the axis."""
    inside = 0 <= z <= c and not (rho < r and z > f)
    if inside:
        return 0.0
    best = float("inf")
    # the section's boundary pieces near the column: top (rho>=r, z=c), wall (rho=r, f<=z<=c),
    # floor (rho<=r, z=f), and bottom (z=0)
    def seg(px, pz, ax, az, bx, bz):
        dx, dz = bx - ax, bz - az
        t = max(0.0, min(1.0, ((px - ax) * dx + (pz - az) * dz) / (dx * dx + dz * dz)))
        return hypot(px - ax - t * dx, pz - az - t * dz)
    for s in ((r, c, 1e9, c), (r, f, r, c), (0, f, r, f), (0, 0, 1e9, 0)):
        best = min(best, seg(rho, z, *s))
    return best


def column_removed(p, n=1500):
    r, c, h, g = p["diameter"] / 2, p["height"], p["depth"], p["growth"]
    f = c - h
    top = c + g
    # removed from the grown box over the column: points in [f, c+g] not within g of the section;
    # for each rho, bisect the lowest z above which nothing is within g (the solid is z-monotone
    # there: a point within g of the section has every point below it, down to f, within g)
    tot = 0.0
    for i in range(n):
        rho = (i + 0.5) / n * r
        lo, hi = f, top
        if dist_section(rho, top, r, f, c) <= g:  # nothing removed
            continue
        for _ in range(60):
            mid = (lo + hi) / 2
            if dist_section(rho, mid, r, f, c) <= g:
                lo = mid
            else:
                hi = mid
        tot += 2 * pi * rho * (top - lo) * (r / n)
    return tot


def whole_box(p):
    q = dict(p, diameter=1e-300)  # the column removes nothing as r -> 0
    L, W, H, s, g = p["length"], p["width"], p["height"], p["fillet"], p["growth"]
    a, b, c, R = L - 2 * s, W - 2 * s, H - 2 * s, s + g
    return a * b * c + 2 * R * (a * b + b * c + c * a) + pi * R * R * (a + b + c) + 4 * pi * R ** 3 / 3


rng = random.Random(1)
worst_v = worst_a = 0
for trial in range(400):
    while True:
        p = dict(length=rng.uniform(2, 60), width=rng.uniform(2, 60), height=rng.uniform(1, 40))
        p["fillet"] = rng.choice([0.0, rng.uniform(0, min(p["length"], p["width"], p["height"]) / 2)])
        p["diameter"] = 2 * rng.uniform(0, min(p["length"], p["width"]) / 2 - p["fillet"])
        p["depth"] = rng.uniform(0, p["height"])
        p["growth"] = rng.choice([rng.uniform(0, p["diameter"]), rng.uniform(0, 3 * p["height"])])
        if domain(p) is None:
            break
    m = measures(p)
    if trial < 60:
        brute = whole_box(p) - column_removed(p)
        ev = abs(brute - m["volume"]) / m["volume"]
        worst_v = max(worst_v, ev)
    e = 1e-5 * p["growth"]
    dv = (measures(dict(p, growth=p["growth"] + e))["volume"]
          - measures(dict(p, growth=p["growth"] - e))["volume"]) / (2 * e)
    ea = abs(dv - m["area"]) / m["area"]
    worst_a = max(worst_a, ea)
    if ea > 1e-7:
        print("AREA MISMATCH", regime(p), p, dv, m["area"])
print(f"volume vs brute force (60 draws): worst rel err {worst_v:.2e}")
print(f"area vs dV/dg (400 draws): worst rel err {worst_a:.2e}")
