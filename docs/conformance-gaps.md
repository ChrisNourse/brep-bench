# Cases from brep-conformance's failures

[brep-conformance](https://github.com/springcraft-ai/brep-conformance) scores a kernel through an
adapter on 3,650 generated cases, each a set of calls whose checks come from a written contract.
cad-kernel scored 60.4% there (suite 2.0.2, cad-kernel 0.26.0). The cases tagged `"conformance"`
carry over the failures that are about the solid a kernel builds, so that the board shows them
too. Each is a drawn instance of a failing family, its numbers rounded, restated as a description
with its answer.

The suite was run again on its own adapter, with cad-kernel 0.28.1 in place of 0.26.0
(`--family fillets/,booleans/,constructions/,modify/,parts/,step/`, seed 1, 3,126 cases). It
failed the same tests as the published run, on nearly the same counts, so the gaps below are
current.

## The cases

| case | the family it is drawn from | cad-kernel 0.28.1 | OCCT |
|---|---|---|---|
| `fillet/l-prism-convex-edges` | fillets/l-prism-convex-edges, refused 20 of 20 | refused | wrong |
| `tangent/boxes-a-hair-apart-united` | booleans/tolerance/box-faces-a-hair-apart, refused 21 of 40 | refused | pass |
| `tangent/cone-tip-on-a-ball-aslant` | booleans/touching/cone-at-its-apex-or-along-a-line, every cone on a ball refused (9 of 9) | refused | pass |
| `tangent/wide-cone-tip-on-a-block-aslant` | the same, 5 of the 8 cones aslant on a block refused | refused | pass |
| `tangent/crossed-cylinders-a-hair-deep-united` | booleans/tolerance/crossing-cylinders-overlapping-by-a-hair, refused 17 of 30 | refused | pass |
| `tangent/equal-cylinders-crossing-a-hair-apart` | booleans/degenerate/equal-cylinders-just-missing, refused 6 of 24, wrong on 5 | refused | pass |
| `boolean/plate-cross-drilled-through-its-holes` | booleans/sequences/drilled-plates, refused 3 of 20 | refused | pass |

Every answer is a closed form or a one-dimensional integral, evaluated with mpmath at 30 digits.
OCCT agrees within the board's 1e-6 on six of them. On the L-prism it closes the corners at the
concave edge's ends its own way, 0.04 short in volume. That case's answer, the prism rounded by
every ball inside it, was checked instead by building that set in cad-kernel as the prism shrunk
and grown by the radius (`offset::shrunk`, `offset::grown`), which matches it.

Notes on what reproducing them showed:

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

## What the board cannot show

Most of cad-kernel's losses there are of kinds this board does not grade. They are recorded here
so that they are not mistaken for gaps a case could show.

- **Unsupported calls, 1,094 of 3,650 cases.** The suite asks for one kernel call per function and
  lets an adapter compose nothing. cad-kernel has no one call for chamfers, lofts through
  sections, sweeps along joined paths, drafts of a solid's faces, a split by a plane, sections,
  the least bounding box, inertia, the nearest point, curvature, displays and several more. A case
  here asks for a solid, however a kernel builds it, so these are refusals or workarounds here,
  not gaps.
- **A round that runs on along its tangent chain.** In `fillets/top-loop-of-a-rounded-prism` and
  `fillets/top-loop-after-corner-fillets`, which fail on volume, the suite names one edge of the
  top loop and expects the round to run round the whole chain. Named edge by edge, as a case here
  names them, cad-kernel builds it (`fillet/rounded-block-top-rim` and a rounded pentagon with
  its top rim rounded both pass).
- **Point classification.** `fillets/rims-of-a-hole-pattern` fails only on its check that sample
  points lie on the right side (its volume and area are right). A plate with a row of holes, every
  top rim rounded, passes here.
- **Reading its own STEP back.** `booleans/tolerance/spheres-overlapping-by-a-hair` and
  `parallel-cylinders-overlapping-by-a-hair` fail when cad-kernel reads back the STEP file it
  wrote ("the shell of face 0 is inside out"). The harness reads every file with its own measurer,
  and both unions, written by cad-kernel and measured here, pass.
- **Invalid input that should be refused** (B18): a self-crossing profile, a hole outside its
  profile, a screw whose turns collide, a negative size, a shell as thick as the part. cad-kernel
  builds these when it should refuse. A case here describes a solid, so there is no case to
  refuse.
- **A seam set by a frame.** The adapter builds each primitive about the origin and maps it onto
  the frame drawn, so where its seam lies follows the frame's x axis. A description says nothing
  of seams.
- **Families with no single answer**, or whose answer the suite gives only as bounds:
  `fillets/concave-meets-convex-corner` (the corner left open),
  `fillets/top-loop-bigger-than-corner-rounds`, and `modify/shell-l-prism-open-at-its-step`, whose
  wall at the opened step is the suite's own reading of a shell.
- **Parts:** threaded fasteners and a bottle cap time out at the suite's 120 s, and three screws
  are refused where a blend meets a thread. A threaded part with a closed form is left for later.
