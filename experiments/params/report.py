"""results.json as Markdown: each kernel's outcomes by kind of instance and by regime, and every
instance one kernel did not pass."""
import json
import os
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
rows = json.load(open(os.path.join(HERE, "results.json")))
kernels = [k for k in ("occt", "cad-kernel", "cadrs") if any(r["kernel"] == k for r in rows)]
MARK = {"pass": "✓", "refused": "R", "wrong": "✗", "crashed": "C", "timeout": "T"}


def tally(rs):
    c = Counter(r["outcome"] for r in rs)
    return " ".join(f"{c[o]} {o}" for o in ("pass", "refused", "wrong", "crashed", "timeout") if c[o])


def cut(by):
    keys = sorted({by(r) for r in rows})
    print(f"| | {' | '.join(kernels)} |\n|---|{'---|' * len(kernels)}")
    for key in keys:
        cells = [tally([r for r in rows if r["kernel"] == k and by(r) == key]) for k in kernels]
        print(f"| {key} | {' | '.join(cells)} |")
    print(f"| **all** | {' | '.join(tally([r for r in rows if r['kernel'] == k]) for k in kernels)} |\n")


cut(lambda r: r["family"])
cut(lambda r: r["regime"])
by = defaultdict(dict)
order = []
for r in rows:
    if r["name"] not in by:
        order.append(r["name"])
    by[r["name"]][r["kernel"]] = r
print(f"| instance | regime | {' | '.join(kernels)} |\n|---|---|{'---|' * len(kernels)}")
for name in order:
    rs = by[name]
    if all(rs[k]["outcome"] == "pass" for k in kernels if k in rs):
        continue
    any_ = next(iter(rs.values()))
    cells = []
    for k in kernels:
        r = rs.get(k)
        if r is None:
            cells.append("")
            continue
        why = r.get("why", "")
        cells.append(MARK[r["outcome"]] + (f" {why[:70]}" if r["outcome"] != "pass" else ""))
    print(f"| {name} | {any_['regime']} | {' | '.join(c.replace('|', '/') for c in cells)} |")
