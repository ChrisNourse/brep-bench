+++
title = "NIST CTC-01 reconstruction"
tags = ["integration", "part", "reference", "machined", "fillet"]
reference = "ctc-01-reconstruction.step.gz"
reference_mesh = "ctc-01-reconstruction.stl.gz"
origin = "NIST PMI Validation Complex Test Case 1, reconstructed in Firmament by Aetheris at 440510e71a2474830c8bdbdc0d993c0bc22dc198"

[volume]
value = 14644822.627806451
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads 14644822.628379038."

[area]
value = 807080.800422481
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads 807080.8004175228."

[centroid]
value = [-2.2926439527348226, -1.3634508949555655, -32.2974419800312]
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads [-2.2926439527065714, -1.3634508949028001, -32.297441981142526]."

[inertia]
value = [[212149900220.1161, 5561771070.500749, -431377544.7503302], [5561771070.500749, 1045794656653.6575, -218525927.22016668], [-431377544.7503302, -218525927.22016668, 1238465647498.6675]]
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads [[212149900226.31253, 5561771070.660169, -431377544.7713518], [5561771070.660169, 1045794656675.801, -218525927.19729817], [-431377544.7713518, -218525927.19729817, 1238465647526.2192]]."
+++

A dog-bone plate with four underside lugs, a top hexagonal boss, slots, through
holes, two side drills with conical points, and notches in the long edges. The lug
root fillets end on the curved waist walls. The model spans x = −400 to 400,
y = −225 to 225, and z = −100 to 50 mm, in the orientation of the reconstruction.

The reference STEP is the Aetheris-authored reconstruction of [NIST PMI Validation Complex Test Case 1](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0). The companion reference mesh comes from Open CASCADE triangulation of that STEP. Both reference files are contributed under the suite's MIT or Apache-2.0 terms.
