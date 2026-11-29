# Cases from brep-conformance's failures

[brep-conformance](https://github.com/springcraft-ai/brep-conformance) scores a kernel through an
adapter on 3,650 generated cases, each a set of calls whose checks come from a written contract.
cad-kernel scored 60.4% there (suite 2.0.2, cad-kernel 0.26.0). The cases tagged `"conformance"`
carry over the failures that are about the solid a kernel builds, so that this board shows them
too. Each is a drawn instance of a failing family, its numbers rounded where that still
reproduces the failure, restated as a description with its answer.

The suite was run again on its own adapter, with cad-kernel 0.28.1 in place of 0.26.0
(`--family fillets/,booleans/,constructions/,modify/,parts/,step/`, seed 1, 3,126 cases). It
failed the same tests as the published run, on nearly the same counts, so the gaps below are
current.

## The cases

| case | the family it is drawn from (cad-kernel's outcome there) | cad-kernel 0.28.1 | OCCT |
|---|---|---|---|
| `fillet/l-prism-convex-edges` | fillets/l-prism-convex-edges (refused 20 of 20) | refused | wrong |
| `fillet/rib-end-rounded-a-hair-under-half-its-width` | fillets/rib-radius-just-under-half-width (refused 1 of 11) | refused | pass |
| `tangent/boxes-a-hair-apart-united` | booleans/tolerance/box-faces-a-hair-apart (refused 21 of 40) | refused | pass |
| `tangent/cone-tip-on-a-ball-aslant` | booleans/touching/cone-at-its-apex-or-along-a-line (every cone on a ball refused, 9 of 9) | refused | pass |
| `tangent/wide-cone-tip-on-a-block-aslant` | the same (5 of the 8 cones aslant on a block refused) | refused | pass |
| `tangent/crossed-cylinders-a-hair-deep-united` | booleans/tolerance/crossing-cylinders-overlapping-by-a-hair (refused 17 of 30) | refused | pass |
| `tangent/equal-cylinders-crossing-a-hair-apart` | booleans/degenerate/equal-cylinders-just-missing (refused 6 of 24, wrong on 5) | refused | pass |
| `boolean/plate-cross-drilled-through-its-holes` | booleans/sequences/drilled-plates (refused 3 of 20) | refused | pass |
| `boolean/skew-cylinders-united` | booleans/overlap/cylinders-crossing (refused 2 of 40) | refused | pass |
| `boolean/thread-crest-on-the-shank-across-its-runout` | booleans/coincident/thread-crest-on-a-shank-across-where-it-runs-out (refused) | refused | pass |
| `sweep/coil-united-with-a-leaning-rod` | constructions/helical-sweep (refused 4 of 30) | refused | pass |
| `edit/flat-cone-foot-round-deleted` | modify/delete-faces-of-turned-parts (refused 3 of 24) | refused | wrong |
| `parts/threaded-nut-countersunk` | parts/fasteners/hex-nut and thin-nut-on-a-fine-pitch (past 120 s, 4 of 4) | timeout | pass |
| `parts/threaded-shank-run-out-and-pointed` | parts/fasteners/hex-head-screw and the socket screws (refused 6 of 6) | refused | pass |
| `parts/knurled-cap-threaded-inside` | parts/molded/bottle-cap (past 120 s) | timeout | pass |
| `fillet/g2-edge` | fillets/g2-equal-area, g2-by-center-radius, g2-curving-most-at-the-middle (unsupported, 24) | pass † | pass † |

### Their answers

- **A closed form or a one-dimensional integral**, evaluated with mpmath at 30 digits, for all
  but three. The threaded parts' volumes are by level slices, as the suite gives them: each level
  slice of a thread's ridge covers, at radius ρ, the fraction w(ρ)/P of the circle there.
- **Two kernels agreeing**, OCCT and springrep, each built from the description alone, for every
  area the closed forms do not reach: the skew cylinders and the coil (both measures), and the
  three threaded parts' areas. They agree to between 3e-11 and 3e-9, and the value is their mean.
  Where a volume has a closed form as well, both kernels agree with it to 1.3e-9 or better.
- **The L-prism**, rounded by every ball inside it, where OCCT closes the corners at the concave
  edge's ends its own way (0.04 short in volume): checked by building that set in cad-kernel as
  the prism shrunk and grown by the radius (`offset::shrunk`, `offset::grown`), which matches it.
- **The flat cone's deleted round** is the cone itself. OCCT's deletion leaves 108.78 of its
  154.85.

### What reproducing them showed

- **The cone on a ball depends on the order of the operands.** cad-kernel unites the ball with
  the cone, and refuses the cone with the ball ("a shell of the arrangement is kept on one side of
  a cone and dropped on another"). The suite's adapter passes the cone first. The case names the
  cone first, and its implementation follows that order.
- **The wide cone on a block is refused in either order.** It needs a half-angle of about 35° or
  more and a lean off the vertical. An upright cone on a block (`tangent/cone-tip-on-face`)
  passes, and so does a cone lying on a block along a line. The suite's line-contact cases all
  pass too.
- **The cross-drilled plate** has its bore wider than the holes and off their axes. Holes that
  cross on their axes (`boolean/cross-drilled-cube`) pass.
- **The rib** is refused when the strip left between its rounds is 10⁻⁷ wide, and built when it
  is 2·10⁻⁸ or 2·10⁻⁷ wide.
- **The threaded parts** fail where a thread meets something turned: cut by a countersink's cone
  (the nut runs past 60 s, and past 150 s), cut by a point's cone or joined over a runout's cone
  (the shank, refused), its crest lying on the plain shank's cylinder (refused), joined to a
  knurled skirt (the cap, 96 s on the machine it was written on; the thread alone joins in under a
  second). The cap's timeout is the one outcome here that depends on the machine.

## How cad-kernel 0.28.1 does on the rest of the board

cad-kernel 0.28.1 was run on every case of the board as it stood before the cases above (588): 541
pass, 13 are built, 28 refused, 5 time out and 1 is wrong (`integration/benchy`). The run is not
recorded here, since the board's results come from its own runs.

The functions the suite counts as unsupported are mostly ones this board already asks for by the
solid they make, which cad-kernel builds from its other operations, flagged † as a workaround:

| category | cases | pass | of them † | not passed |
|---|---|---|---|---|
| `chamfer/` | 41 | 38 | 25 | 3 refused: the elliptic rims and the spline boss's rim |
| `draft/` | 15 | 15 | 15 | |
| `loft/` | 7 | 7 | 0 | |
| `sweep/` (before the coil) | 14 | 14 | 4 | |
| `edit/` (pushes, moves, deletions) | 52 | 52 | 5 | |
| variable-radius rounds and chamfers | 7 | 6 | 6 | 1 refused: `fillet/variable-radius-semicircular-rim` |

So this board already shows those features as workarounds and the few cad-kernel cannot reach at
all as refusals. `fillet/g2-edge` adds a curvature-continuous blend, defined by its section as
`fillet/conic-edge` defines a conic one.

## What the board cannot show

Most of cad-kernel's other losses there are of kinds this board does not grade. They are recorded
here so that they are not mistaken for gaps a case could show.

- **Unsupported calls, 1,094 of 3,650 cases.** The suite asks for one kernel call per function and
  lets an adapter compose nothing. cad-kernel has no one call for chamfers, lofts through
  sections, sweeps along joined paths, drafts of a solid's faces, a split by a plane, sections,
  the least bounding box, inertia, the nearest point, curvature, displays and several more. A case
  here asks for a solid, however a kernel builds it (above). The queries (nearest points,
  curvature, rays, displays, hidden lines, sections as curves, clashes) give no solid at all.
- **A round that runs on along its tangent chain.** In `fillets/top-loop-of-a-rounded-prism` and
  `fillets/top-loop-after-corner-fillets`, which fail on volume, the suite names one edge of the
  top loop and expects the round to run round the whole chain. Named edge by edge, as a case here
  names them, cad-kernel builds it (`fillet/rounded-block-top-rim` and a rounded pentagon with
  its top rim rounded both pass).
- **A solid reached by a path.** `fillets/after-a-union` and `across-a-mirror-join` round edges of
  a solid built as a union or a mirror join, and `parts/housings/motor-mount` rounds the inside
  edge of a bracket built as a union, whose end faces are left in pieces. A case here states the
  solid, not the path to it; built directly, the same solids are `fillet/l-prism-convex-edges`,
  a block with one edge rounded, and the L-shaped brackets already here.
- **Point classification.** `fillets/rims-of-a-hole-pattern` fails only on its check that sample
  points lie on the right side (its volume and area are right). A plate with a row of holes, every
  top rim rounded, passes here.
- **cad-kernel's own measures and mesh.** `constructions/revolve`, `booleans/touching/torus-around-a-cylinder`
  and `booleans/scale/microns-to-metres-spheres` fail on the mesh cad-kernel gives for display (its
  exact measures are right), and the other cases at the scale of metres time out in cad-kernel's
  centroid. The harness measures the STEP file and meshes it with its own reader.
- **Reading its own STEP back.** `booleans/tolerance/spheres-overlapping-by-a-hair`,
  `parallel-cylinders-overlapping-by-a-hair` and one of `booleans/sequences/random-chains` fail
  when cad-kernel reads back the STEP file it wrote ("the shell of face 0 is inside out"). The
  harness reads every file with its own measurer, and those unions, written by cad-kernel and
  measured here, pass.
- **Invalid input that should be refused** (B18): a self-crossing profile, a hole outside its
  profile, a screw whose turns collide, a negative size, a shell as thick as the part. cad-kernel
  builds these when it should refuse. A case here describes a solid, so there is no case to
  refuse.
- **A seam set by a frame.** The adapter builds each primitive about the origin and maps it onto
  the frame drawn, so where its seam lies follows the frame's x axis. A description says nothing
  of seams.
- **Families with no single answer**, or whose answer the suite gives only as bounds: the
  set-back corners (`fillets/set-back-corner`, `g2-set-back-corner`) and the three radii at a
  corner (`fillets/three-radii-at-a-corner`), whose corner patch is any the kernel chooses;
  `fillets/concave-meets-convex-corner` (the corner left open);
  `fillets/top-loop-bigger-than-corner-rounds`; and `modify/shell-l-prism-open-at-its-step`, whose
  wall at the opened step is the suite's own reading of a shell. The specification asks a corner
  where blends meet to be stated as a composition with one answer; these have none to state.
