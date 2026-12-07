"""The instances of offset/blind-bored-block-grown-past-its-bore the sweep runs: the public one,
its regimes, the boundaries between them, the edges of its parameter space, corners where those
meet, and a fuzz of seeded draws from the whole space.  Each is (name, family, params)."""
import random
from math import sqrt

from oracle import DEFAULT, domain, regime

E = 1e-6  # a relative nudge across a boundary: under any kernel's tolerance? not necessarily


def at(**kw):
    return dict(DEFAULT, **kw)


def named():
    r, g = 3.0, 4.0
    cusp = g - sqrt(g * g - r * r)  # the floor's grown plane through the dimple's lowest point
    out = [
        ("public", "public", at()),
        # one inside each regime
        ("open", "regime", at(growth=2)),
        ("capped", "regime", at(growth=2, depth=1)),
        ("dimple", "regime", at()),
        ("flat-dimple", "regime", at(depth=1)),
        # the boundaries between regimes, on them and a nudge either side
        ("horn: growth = radius", "boundary", at(growth=3)),
        ("horn - 1e-6", "boundary", at(growth=3 * (1 - E))),
        ("horn + 1e-6", "boundary", at(growth=3 * (1 + E))),
        ("floor level with top: depth = growth < radius", "boundary", at(growth=2, depth=2)),
        ("depth = growth + 1e-6", "boundary", at(growth=2, depth=2 * (1 + E))),
        ("depth = growth - 1e-6", "boundary", at(growth=2, depth=2 * (1 - E))),
        ("floor plane through the dimple's cusp", "boundary", at(depth=cusp)),
        ("cusp - 1e-6", "boundary", at(depth=cusp * (1 - E))),
        ("cusp + 1e-6", "boundary", at(depth=cusp * (1 + E))),
        ("triple point: growth = radius = depth", "corner", at(growth=3, depth=3)),
        # the edges of the space
        ("growth -> 0 (1e-3)", "edge", at(growth=1e-3)),
        ("growth -> 0 (1e-6)", "edge", at(growth=1e-6)),
        ("growth huge (100)", "edge", at(growth=100)),
        ("depth -> 0 (1e-2)", "edge", at(depth=1e-2)),
        ("depth -> 0, growth < radius", "edge", at(depth=1e-2, growth=1)),
        ("floor -> 0 (1e-3 thick)", "edge", at(depth=10 - 1e-3)),
        ("floor -> 0, growth < radius", "edge", at(depth=10 - 1e-3, growth=1)),
        ("bore -> 0 (diameter 0.02)", "edge", at(diameter=0.02)),
        ("bore -> 0, growth < radius", "edge", at(diameter=0.02, growth=0.005)),
        ("wall -> 0 (0.01 thick)", "edge", at(diameter=19.98)),
        ("wall -> 0, growth < radius", "edge", at(diameter=19.98, growth=2)),
        ("fillet small (0.01)", "edge", at(fillet=0.01)),
        ("fillet 1", "edge", at(fillet=1)),
        ("fillet -> half height (4.99)", "edge", at(fillet=4.99)),
        ("rim -> fillet (0.01 of flat)", "edge", at(fillet=1, diameter=17.98)),
        ("thin plate (height 1)", "edge", at(height=1, depth=0.5)),
        ("oblong (30 x 12)", "edge", at(length=30, width=12)),
        ("long and narrow (200 x 7)", "edge", at(length=200, width=7)),
        ("scaled x1000", "edge", {k: v * 1000 for k, v in DEFAULT.items()}),
        ("scaled x0.001", "edge", {k: v / 1000 for k, v in DEFAULT.items()}),
        # corners: edges and boundaries at once
        ("fillet + horn", "corner", at(fillet=2, growth=3)),
        ("thin wall + horn", "corner", at(diameter=19.98, growth=9.99)),
        ("thin floor + open", "corner", at(depth=9.999, growth=0.5)),
        ("fillet + thin wall + capped", "corner", at(fillet=2, diameter=15.9, growth=2, depth=1)),
        ("thin plate + fillet + flat-dimple", "corner", at(height=2, fillet=0.5, depth=0.3,
                                                          diameter=10)),
    ]
    for name, _, p in out:
        assert domain(p) is None, (name, domain(p))
    return out


def fuzz(seed, n):
    """`n` draws from the whole space, seeded: sizes log-uniform about the public block's, the
    fillet none half the time, the depth uniform or log-uniform, the growth log-uniform from a twentieth of the bore's radius to
    five times it, so every regime is drawn."""
    rng = random.Random(seed)
    out = []
    while len(out) < n:
        p = dict(length=20 * 4 ** rng.uniform(-1, 1), width=20 * 4 ** rng.uniform(-1, 1),
                 height=10 * 4 ** rng.uniform(-1, 1))
        least = min(p.values())
        p["fillet"] = 0.0 if rng.random() < 0.5 else rng.uniform(0, 0.45 * least)
        flat = min(p["length"], p["width"]) / 2 - p["fillet"]
        r = rng.uniform(0.05, 0.95) * flat
        p["diameter"] = 2 * r
        p["depth"] = (rng.uniform(0.02, 0.98) if rng.random() < 0.5
                      else 0.98 * 10 ** rng.uniform(-2, 0)) * p["height"]
        p["growth"] = r * 10 ** rng.uniform(-1.3, 0.7)
        p = {k: float(f"{v:.6g}") for k, v in p.items()}
        if domain(p) is None:
            out.append((f"fuzz {seed}:{len(out)}", "fuzz", p))
    return out


if __name__ == "__main__":
    for name, fam, p in named() + fuzz(1, 40):
        print(f"{fam:9} {regime(p):12} {name}")


def secret(seed, n):
    """`n` draws as the proposal's secret set: half within a random log-distance (1e-10 to 1e-2,
    relative) of one of the three boundaries, on a random side, the other half across the regimes
    as `fuzz` draws them.  Each is (name, family, params, near), near the boundary's name or None."""
    rng = random.Random(f"secret {seed}")
    out = []
    base = [p for _, _, p in fuzz(f"secret {seed} base", n)]
    for i, p in enumerate(base):
        near = None
        if i % 2 == 0:
            r = p["diameter"] / 2
            near = rng.choice(["horn", "level", "cusp"])
            eps = 10 ** rng.uniform(-10, -2) * rng.choice([-1, 1])
            if near == "horn":
                p = dict(p, growth=r * (1 + eps))
            elif near == "level":
                g = r * rng.uniform(0.1, 0.95)
                p = dict(p, growth=g, depth=min(g * (1 + eps), 0.999 * p["height"]))
            else:
                g = r * rng.uniform(1.05, 3)
                cusp = g - sqrt(g * g - r * r)
                p = dict(p, growth=g, depth=min(cusp * (1 + eps), 0.999 * p["height"]))
            if domain(p) is not None:
                p, near = base[i], None
        out.append((f"secret {seed}:{i}", "secret", p, near))
    return out
