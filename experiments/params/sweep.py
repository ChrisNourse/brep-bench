#!/usr/bin/env python3
"""Runs offset/blind-bored-block-grown-past-its-bore over its parameter space (instances.py) on
some kernels, each instance graded as the harness grades a case: the runner writes STEP, the
harness reads what the file is made of (harness/step.py) and measures its solid
(harness/mass/), within 1e-6 of oracle.py's closed form; where the file cannot be measured, the
runner's own measures, from a second run without STEP.

    python3 experiments/params/sweep.py [--kernel occt --kernel cadrs ...] [--fuzz 40] [--seed 1]
"""
import argparse
import concurrent.futures
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "harness"))
sys.path.insert(0, HERE)
import run as harness  # noqa: E402
import step  # noqa: E402
from instances import fuzz, named, secret  # noqa: E402
from oracle import measures, regime  # noqa: E402

CASE = "offset/blind-bored-block-grown-past-its-bore"
REL = 1e-6


def command(name):
    k = next(k for k in json.load(open(os.path.join(ROOT, "kernels.json")))["kernels"]
             if k["name"] == name)
    return k["command"]


def execute(cmd, params, out_stl, out_step, timeout):
    env = dict(os.environ, BREP_BENCH_PARAMS=json.dumps(params))
    env.pop("BREP_BENCH_WARM", None)
    argv = cmd + [CASE, out_stl] + ([out_step] if out_step else [])
    t = time.monotonic()
    try:
        p = subprocess.run(argv, capture_output=True, text=True, timeout=timeout, cwd=ROOT, env=env)
    except subprocess.TimeoutExpired:
        return None, f"timeout ({timeout} s)", time.monotonic() - t
    reply = harness.last_json(p.stdout)
    if p.returncode != 0 or reply is None:
        tail = (p.stderr.strip().splitlines() or [f"exit {p.returncode}"])
        why = next((l for l in tail if "panicked" in l or "Error" in l), tail[-1])
        return None, f"crashed: {why.strip()[:160]}", time.monotonic() - t
    return reply, None, time.monotonic() - t


def missed(got, want):
    out = []
    for key in ("volume", "area"):
        g = got.get(key)
        if g is None or abs(g - want[key]) > REL * abs(want[key]):
            rel = None if g is None else (g - want[key]) / want[key]
            out.append(f"{key} {g:.10g} vs {want[key]:.10g} ({rel:+.1e})" if g is not None
                       else f"no {key}")
    return out


def one(kernel, cmd, inst, timeout):
    name, family, p = inst[:3]
    want = measures(p)
    row = dict(kernel=kernel, name=name, family=family, regime=regime(p), params=p, want=want)
    if len(inst) > 3:
        row["near"] = inst[3]
    with tempfile.TemporaryDirectory() as tmp:
        stl, stp = os.path.join(tmp, "out.stl"), os.path.join(tmp, "out.step")
        reply, err, secs = execute(cmd, p, stl, stp, timeout)
        row["seconds"] = round(secs, 3)
        if err:
            row.update(outcome="timeout" if err.startswith("timeout") else "crashed", why=err)
            return row
        if reply.get("status") != "ok":
            row.update(outcome="refused", why=reply.get("reason", "")[:200])
            return row
        got, source = None, None
        if os.path.exists(stp):
            made = step.read(stp)
            verdict = step.verdict(made)
            row["step"] = verdict
            if verdict not in ("brep", "faceted"):
                row.update(outcome="wrong", why=f"its STEP is {verdict}")
                return row
            m = harness.mass_of(stp, 60)
            if "invalid" in m:
                row.update(outcome="wrong", why=f"its STEP holds no solid: {m['invalid'][:150]}")
                return row
            if "error" not in m:
                got, source = m, "step"
                if m["volume"] < 0:
                    row.update(outcome="wrong", why="inside out", got=m["volume"])
                    return row
            else:
                row["mass_error"] = m["error"][:150]
        if got is None:
            reply2, err2, _ = execute(cmd, p, stl, None, timeout)
            if err2 or reply2.get("status") != "ok":
                row.update(outcome="wrong", why=f"unmeasurable STEP, and no measures: {err2}")
                return row
            got, source = reply2, "own"
        row["got"] = {k: got.get(k) for k in ("volume", "area")}
        row["measured"] = source
        why = missed(got, want)
        row.update(outcome="pass" if not why else "wrong", why="; ".join(why))
        return row


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kernel", action="append")
    ap.add_argument("--fuzz", type=int, default=40)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--timeout", type=float, default=120)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--only", help="a substring of the instances' names")
    ap.add_argument("--secret", type=int, help="run a secret set from this seed instead")
    ap.add_argument("--secret-n", type=int, default=16)
    ap.add_argument("--out", default=os.path.join(HERE, "results.json"))
    a = ap.parse_args()
    kernels = a.kernel or ["occt", "cad-kernel", "cadrs"]
    insts = secret(a.secret, a.secret_n) if a.secret is not None else named() + fuzz(a.seed, a.fuzz)
    if a.only:
        insts = [i for i in insts if a.only in i[0]]
    jobs = [(k, command(k), i) for k in kernels for i in insts]
    rows = []
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        for row in ex.map(lambda j: one(*j, a.timeout), jobs):
            rows.append(row)
            print(f"{row['kernel']:11} {row['outcome']:8} {row['regime']:11} {row['name'][:44]:44} "
                  f"{row.get('why', '')[:90]}", flush=True)
    old = json.load(open(a.out)) if os.path.exists(a.out) else []
    keep = {(r["kernel"], r["name"]) for r in rows}
    json.dump([r for r in old if (r["kernel"], r["name"]) not in keep] + rows,
              open(a.out, "w"), indent=1)


if __name__ == "__main__":
    main()
