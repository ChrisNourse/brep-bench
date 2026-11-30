// #3DBenchy tumbled along a spline: the boat of integration/benchy, given as that case's STEP
// file, rolled 360 degrees, pitched 180 and yawed 90 about lines through (0, 0, 15) fixed in
// space while that point is carried along the cubic Bezier through (0, 0, 15), (80, 0, 15),
// (120, 80, 75) and (200, 80, 75), and everything it passes through.
//
// Refused: the solventc this runner builds (v0.1.28) reads no STEP file — a given module, `use
// benchy` naming the body `benchy.step` beside the document gives, came after it — so the given
// boat cannot be taken in, and a boat drawn in its place would be another solid.
//
// geomsolver's main (147f478, past v0.1.41) takes the boat in, `use benchy` and `solid(benchy)`
// writing its 1385 faces as given, and states the tumble as three frames, each riding on the one
// before (`yaw turns(0.25)` about the upright through o; `pitch` in it, `turns(0.5)` about the line
// along y; `roll` in that, `turns(1)` about the line along x; `some t in (0deg, 360deg): p in
// benchy at(under: roll) t`), but refuses the sweep: E080, `benchy`'s B-spline faces have no
// closed-form nearest point, so the body is read as no material field.
