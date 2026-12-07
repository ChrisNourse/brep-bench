# A parameterized case, swept: `offset/blind-bored-block-grown-past-its-bore`

A prototype, not part of the bench. It asks two things of one case: what happens to OCCT,
cad-kernel and cadrs across the whole space of the case's numbers, its edges and corners and a fuzz
of it; and what that says about how brepbench.org could grade cases over parameters, with a secret
set, after the families of #62 were taken out again in #63.

    python3 experiments/params/oracle.py          # the closed form, checked at the public instance
    python3 experiments/params/check_oracle.py    # checked against brute force and Steiner
    python3 experiments/params/instances.py       # the instances and their regimes
    python3 experiments/params/sweep.py [--kernel occt ...] [--fuzz 40] [--seed 1]
    python3 experiments/params/report.py          # results.json as the tables below

The three implementations read their numbers from `BREP_BENCH_PARAMS`, a JSON object in the
environment, each through a two-line helper (`kernels/occt/params.py`,
`kernels/cad-kernel/src/params.rs`, `kernels/cadrs/src/params.rs`) whose defaults are the case's own
numbers, so with nothing set they build the public instance as before.

## The parameters

| name | public | range | meaning |
|---|---|---|---|
| `length`, `width` | 20, 20 | > 0 | the block's sides in x and y, centred on the z axis |
| `height` | 10 | > 0 | the block's height, from z = 0 |
| `fillet` | 0 | [0, min(length, width, height)/2) | all twelve of the block's edges rounded, before it is bored |
| `diameter` | 6 | (0, min(length, width) − 2·fillet) | the bore's; its rim stays on the top's flat |
| `depth` | 8 | (0, height) | the bore's, from the top: it stays blind |
| `growth` | 4 | > 0 | how far the bored block is grown, joined round |

The fillet is read as every edge of the block rounded to one radius, so the block is
`(box ⊖ B_s) ⊕ B_s`; the bore's rim must lie on the top's flat, or the closed form below does not hold.

## The closed form, in four regimes

Away from the bore the solid is the rounded block grown, a box rounded to `s + g` (Steiner's formula
gives its volume and area). Over the bore's column, at distance ρ from the axis, the solid reaches up
to the higher of two surfaces:

* `T(ρ) = H + √(g² − (r − ρ)²)`, the torus of radius g about the rim (within g of the rim); and
* `F = H − depth + g`, the floor grown up by g (within g of the floor).

Below `T`, where `r − ρ > g`, there is nothing, so the hole stays open. Which surface wins where
splits the space into four regimes with four different sets of faces over the mouth:

| regime | when | over the bore's mouth |
|---|---|---|
| **open** | g < r, depth > g | a narrower hole: radius r − g, floor raised to F, a quarter of a ring torus round its mouth |
| **capped** | g < r, depth ≤ g | the hole closed by the floor's plane at F ≥ H, inside a collar of ring torus |
| **dimple** (public) | g ≥ r, and the floor's plane below the dimple's cusp | the inner part of a spindle torus down to a cusp on the axis; the floor plays no part |
| **flat-dimple** | g ≥ r, the floor's plane above the cusp | a spindle-torus collar round a flat disc at F |

Their boundaries are where the kernels' choices change: `g = r` (the horn torus: the hole closes to a
needle), `depth = g` (the floor's plane level with the top), and `depth = g − √(g² − r²)` (the floor's
plane through the cusp). All three meet at `g = r = depth`. `oracle.py` is the formula, one
expression with a `min` and two branches. It is checked two ways that owe it nothing
(`check_oracle.py`): the volume over the column by brute force from the distance function, which
converges on it to 1e-12 in each regime; and the area as dV/dg (Steiner: a body grown by g changes
volume at the rate of its area), to 1e-8 over 400 draws. And cad-kernel agrees with it to 1e-6 on
77 instances across all four regimes.

## The instances

`instances.py` gives 40 named instances and a seeded fuzz of 40:

* **regime**: one inside each.
* **boundary**: on each of the three boundaries, and 1e-6 (relative) either side.
* **edge**: the ends of each range: growth 1e-3 and 1e-6 and 100, depth 1e-2, a floor 1e-3 thick,
  a bore 0.02 across, a wall 0.01 thick, fillets of 0.01, 1 and 4.99 (of a height of 10), the rim
  0.01 from the fillet, a plate 1 thick, oblong and long blocks, and everything scaled by 1000 and
  by 1/1000.
* **corner**: two at once: fillet with horn, a thin wall with horn, a thin floor with an open hole,
  and so on, and the triple point.
* **fuzz**: sizes log-uniform within a factor of 4 of the public block, a fillet half the time, the
  bore's radius uniform across the flat, the depth uniform or log-uniform, and the growth
  log-uniform from a twentieth of the bore's radius to five times it, so every regime is drawn.

## Results

80 instances on each kernel, each graded as the bench grades a case: the runner writes STEP, the
harness reads what the file is made of and measures its solid (`harness/mass/`), within 1e-6 of the
closed form. OCCT is `cadquery-ocp` 8.0.1.1.0, cad-kernel 0.34.0, cadrs at `066602c`.

By kind of instance:

| | occt | cad-kernel | cadrs |
|---|---|---|---|
| boundary | 2 pass 7 refused | 7 pass 2 refused | 9 pass |
| corner | 4 pass 1 refused 1 wrong | 6 pass | 6 pass |
| edge | 10 pass 7 refused 3 wrong | 19 pass 1 refused | 19 pass 1 refused |
| fuzz | 29 pass 7 refused 4 wrong | 40 pass | 33 pass 7 refused |
| public | 1 refused | 1 pass | 1 pass |
| regime | 3 pass 1 refused | 4 pass | 4 pass |
| **all** | 48 pass 24 refused 8 wrong | 77 pass 3 refused | 72 pass 8 refused |

By regime:

| | occt | cad-kernel | cadrs |
|---|---|---|---|
| capped | 12 pass 2 refused | 14 pass | 12 pass 2 refused |
| dimple | 21 refused 8 wrong | 29 pass | 29 pass |
| flat-dimple | 5 pass 1 refused | 6 pass | 6 pass |
| open | 31 pass | 28 pass 3 refused | 25 pass 6 refused |
| **all** | 48 pass 24 refused 8 wrong | 77 pass 3 refused | 72 pass 8 refused |

Every instance some kernel did not pass (R refused, ✗ wrong):

| instance | regime | occt | cad-kernel | cadrs |
|---|---|---|---|---|
| public | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| dimple | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| horn: growth = radius | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| horn - 1e-6 | open | ✓ | R the sweep of `far` (plane) united: a shell of the arrangement is kept  | ✓ |
| horn + 1e-6 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| floor level with top: depth = growth < radius | capped | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| depth = growth + 1e-6 | open | ✓ | R the join of `near` (plane) and face 6 (cylinder) united: a piece of a  | ✓ |
| depth = growth - 1e-6 | capped | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| floor plane through the dimple's cusp | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| cusp - 1e-6 | flat-dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| cusp + 1e-6 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| triple point: growth = radius = depth | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| growth -> 0 (1e-6) | open | ✓ | R the join of `near` (plane) and face 6 (cylinder) united: a shell of th | R invalid profile: a region with no area |
| growth huge (100) | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| floor -> 0 (1e-3 thick) | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| bore -> 0 (diameter 0.02) | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fillet small (0.01) | dimple | ✗ its STEP is open | ✓ | ✓ |
| fillet 1 | dimple | ✗ its STEP is open | ✓ | ✓ |
| fillet -> half height (4.99) | dimple | ✗ its STEP is open | ✓ | ✓ |
| oblong (30 x 12) | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| long and narrow (200 x 7) | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| scaled x1000 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| scaled x0.001 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fillet + horn | dimple | ✗ its STEP is open | ✓ | ✓ |
| fuzz 1:0 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:1 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:6 | open | ✓ | ✓ | R operation failed: the face's slab encloses 5.826321e1, not about its e |
| fuzz 1:8 | dimple | ✗ area 3284.600128 vs 3284.589133 (+3.3e-06) | ✓ | ✓ |
| fuzz 1:10 | dimple | ✗ its STEP is open | ✓ | ✓ |
| fuzz 1:11 | open | ✓ | ✓ | R operation failed: the face's slab encloses 2.152819e1, not about its e |
| fuzz 1:14 | capped | ✓ | ✓ | R operation failed: the face's slab encloses 8.829517e1, not about its e |
| fuzz 1:16 | capped | ✓ | ✓ | R operation failed: the face's slab encloses 6.132733e0, not about its e |
| fuzz 1:17 | open | ✓ | ✓ | R operation failed: the face's slab encloses 2.001517e0, not about its e |
| fuzz 1:20 | dimple | ✗ its STEP is open | ✓ | ✓ |
| fuzz 1:21 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:22 | open | ✓ | ✓ | R operation failed: the face's slab encloses 7.036447e1, not about its e |
| fuzz 1:25 | dimple | ✗ its STEP is open | ✓ | ✓ |
| fuzz 1:27 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:28 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:32 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:34 | dimple | R BRepOffsetAPI_MakeOffsetShape answered done but made no shape of the s | ✓ | ✓ |
| fuzz 1:38 | open | ✓ | ✓ | R operation failed: the face's slab encloses 1.158006e1, not about its e |

## What it found

Each kernel fails somewhere different, and one public instance shows none of it.

* **OCCT is right everywhere the bore's faces survive, and nowhere they don't.** It passes the
  open, capped and flat-dimple regimes (48 of 51 instances there, refusing the 3 on or 1e-6 from
  the `level` and `cusp` boundaries), and in the dimple regime, where
  the bore's wall (its offset would have radius r − g < 0) and its floor both vanish, it fails
  every time, in two ways that split exactly on the fillet. With a sharp block, all 21 are refused
  (`MakeOffsetShape` reports itself done and makes nothing), which the bench ranks well. With a
  filleted block, all 8 are **wrong without a word**: `BRepCheck_Analyzer` calls the solid valid,
  but it keeps a seventh plane that should not be there: the bore floor's offset, a disc of radius
  3 at z = 6, buried inside the solid. With a fillet of 1
  its area is 2962.37 against 2922.09 (1.4%), and the STEP it writes holds 28 faces and no solid.
  The public instance shows only the refusal. Only the fillet parameter finds the wrong answers.
* **cad-kernel passes everything but three instances 1e-6 from a boundary, on the open side**:
  a hole left 3e-6 across (`horn − 1e-6`), a wall left 2e-6 tall (`depth = growth + 1e-6`), and a
  growth of 1e-6. It refuses all three, naming the faces that met. It gets none wrong. The fuzz
  found nothing in it (40 of 40).
* **cadrs passes every boundary, edge and corner**, all of them but a growth of 1e-6, which it
  refuses. But it **refuses 7 of the 40 fuzz draws**, every one a filleted block grown by less than
  about a third of its fillet's radius ("the face's slab encloses …, not about its ends' …", a check
  in its offset). That holds whatever the bore is: with a fillet of 2 it refuses growths up to 0.5
  and builds from 0.8, the same words at either diameter.
* **The closed form itself was checked by three kernels.** cad-kernel and cadrs each agree with it
  to 1e-6 on all 29 dimple instances, and OCCT on 48 others, on top of the brute force.

Two lessons for the design:

1. **Probes at the geometry's boundaries and random draws find different things.** The targeted
   probes found cad-kernel's refusals (the fuzz never came within 1e-6 of a boundary) and the
   horn, cusp and level-floor refusals in OCCT. The fuzz found cadrs's, which lie on a boundary of
   the *kernel's* (growth against fillet), not of the geometry's. No case author could have listed
   it, because the closed form doesn't change there (the block's rounds are `s + g` either way).
   So the design needs both.
2. **The most valuable result is a silent wrong answer next to a refusal.** OCCT refuses the public
   instance, which looks honest, but it gets 8 nearby instances wrong. A board that shows only the
   public instance credits OCCT with an honest refusal and nothing worse.

Cost: a median of 0.78 s an instance for OCCT (mostly Python starting), 0.18 s for cad-kernel and
0.03 s for cadrs, plus measuring the STEP, which the harness caches by the file's hash. The 240
runs took 84 s of runner time in all, on 4 cores.

## How brepbench.org could do it

### What went wrong with families (#62, #63)

#62 graded a family at 20 variations drawn uniformly from a **public** fixed seed, passed it only
if **all 20** passed, and ran it on **every run**. #63 took it out because it cost every kernel
twenty times the CPU for little coverage, and pinned the two cad-kernel bugs it found as fixed cases.
This sweep shows why uniform draws were weak, and what they are still good for. Most draws land in
the middle of a regime, which a kernel that builds the public instance usually builds too. They
reach a kernel's *own* weak spots (cadrs's fillet) but not the geometry's thin ones, which lie
1e-6 from a boundary.

### The proposal: one case, three tiers of instances

**1. A case may declare its parameters; its public instance stays the case.** The id, the page,
the grade and the board's tallies are as they are now. The header gains the parameters, their
ranges (a bound may be an expression of earlier parameters), the boundaries where the solid's
make-up changes, and the measures as formulas. #62's whitelisted evaluator does this, with one
addition, `if(cond, a, b)`, since these closed forms are piecewise:

```toml
[params]
length   = {value = 20, range = [0, 200]}
width    = {value = 20, range = [0, 200]}
height   = {value = 10, range = [0, 100]}
fillet   = {value = 0,  range = [0, "min(length, width, height)/2"], closed = "low"}
diameter = {value = 6,  range = [0, "min(length, width) - 2*fillet"]}
depth    = {value = 8,  range = [0, "height"]}
growth   = {value = 4,  range = [0, "5*max(length, width, height)"]}

[boundaries]   # each where its expression is zero: the probes' targets
horn  = "growth - diameter/2"
level = "depth - growth"
cusp  = "growth - sqrt(growth**2 - (diameter/2)**2) - depth"

[let]
r  = "diameter/2"
u1 = "min(r, if(depth >= growth, growth, sqrt(2*growth*depth - depth**2)))"
# ...
[volume]
formula = "V0 - pi*(r - u1)**2*depth - Vt"
```

The formula is checked against the case's **As a set** at the probes by brute force, as
`check_oracle.py` does here. That tests the case, not the kernels, once, when the case changes.

**2. Implementations read their numbers at run time.** The harness puts an instance in
`BREP_BENCH_PARAMS` (JSON, in the environment, because the runner's third argument is now OUT.step)
and each kernel reads it through a helper whose defaults are the public numbers. A runner that
knows nothing of it builds the public instance unchanged, so no kernel has to move at once. A
kernel opts a case in by parameterizing its file. Where it has not, its instances show as missing
(—), which says nothing about it. The harness can tell the difference: an implementation whose
first probe, which changes every parameter, comes back as the public solid has ignored its
parameters, and is marked so rather than graded wrong forty times.

**3. Three tiers.**

| tier | what | who sees the numbers | when it runs |
|---|---|---|---|
| **public instance** | the case as now | everyone | every run, graded as now |
| **probes** | generated from the header: on each boundary and 1e-9, 1e-6 and 1e-3 either side, at each pair of boundaries meeting (corners), at each end of each range (edges), and one per regime; ~20–40 a case | everyone: they are regression tests | nightly, and when the implementation or the kernel's version changes (`changed.py`) |
| **secret set** | ~16 a case, from a seed in a repository secret: half near a named boundary at a random log-distance (1e-10 to 1e-2), half anywhere in the ranges | no one until it rotates | nightly, in the same workflow |

The probes are generated rather than hand-picked, so a case author writes three boundary
expressions, not forty instances. They catch what this sweep's named instances caught (OCCT,
cad-kernel). The secret set catches what the fuzz caught (cadrs), and it is secret so it stays a
*measurement*. With AI agents writing kernels against the board, any public instance becomes a
target, and passing a fixed list says less every month it stays fixed.

**4. Keeping the secret secret, and fair.**

* All kernels run **the same secret instances within a rotation** (drawn from the seed, the case
  and the instance's index), so their scores compare and don't jitter from night to night.
* The scheduled workflow holds the seed (`BREP_BENCH_SEED`). CI doesn't run on pull requests, so
  no fork's code ever sees it.
* For the secret set the harness publishes only each kernel's count of each outcome: no hint of
  which instances failed, where they lie, their parameters, their measures, or the runner's
  **reason**, which can carry a parameter (OCCT's says "offset by 4.0"). Secret runs keep no logs, and run with no network (`unshare -n`), so a runner
  cannot send its numbers out. A runner still sees them, as it must. That is accepted: runners are
  code reviewed in pull requests.
* Commit, then reveal. At the start of a rotation the board publishes the seed's SHA-256. At its
  end (each SPEC version, or quarterly) it publishes the seed and every secret instance's full
  result. Anyone can check that the instances were fixed in advance, and each one a kernel failed
  is **promoted to a probe**, public from then on, as #63 pinned the families' finds as fixed cases.
* A failure is reproduced only after the reveal. Until then a maintainer has the public probes,
  which are the place to look first, and the count, which says whether a fix helped.

**5. Grading and the board.** Each instance is graded as a case is, to 1e-6 against the formula.
A case's grade stays its public instance's, so the board's tallies don't move. Beside it go two
counts, **probes** (37/40) and **secret** (14/16), each split into refused and wrong, and on the
case page a strip of cells by regime and boundary, like the table above. No "all must pass": in
#62 one hair-thin instance made a whole family fail and hid the rest. Refused still ranks above
wrong, and one mark matters more than any count: **wrong at a probe or secret instance while
passing or refusing the public one**, OCCT's filleted dimple here. A silent wrong answer next to the
case is what a user most needs to know about.

**6. Cost.** At this sweep's prices (0.03–0.8 s an instance), 56 instances is 2 to 45 seconds a
case per kernel. That is affordable nightly for a few dozen cases, not for all 300 on every push.
So:

* Only cases with boundaries get parameters: offsets past a feature, rounds that meet, tangencies,
  near-coincident faces. A box has no boundary worth probing. Start with ten.
* Probes and secret instances run in the nightly workflow (as the slow tier does in geomsolver),
  not in the run a pull request's author makes.
* Only instances whose implementation, kernel version or case changed are re-run (`changed.py`
  already plans by case), and the STEP measures are already cached by the file's hash.

**7. What doesn't fit.** An *unsettled* case has no formula, so its secret instances would have no
answer. They need two kernels to agree to 1e-8 on each instance, which can't be shown without the
numbers. Keep the secret tier to cases with a closed form. Probes can still be graded "built", and
agreement shown, as an unsettled case is now.

### Next steps, if this is the direction

1. Restore #62's header parser and evaluator (from `056d6c9`), adding `if` and `[boundaries]`.
2. Generate probes from `[boundaries]` and ranges (`instances.py` here, made generic).
3. Grade instances as rows of their parent case in `results/*.json`, and add the probe and secret
   counts to the case page and the kernel page.
4. Add a nightly workflow with the seed secret, the redaction and no network, and the reveal at
   rotation.
5. Turn this case into the first one, under a title that no longer promises "past its bore", since
   the family spans all four regimes. Then nine more cases with boundaries.
