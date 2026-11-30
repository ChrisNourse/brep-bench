//! Two solid cylinders, 26 long, that cross at right angles, united. The first has radius 2 and
//! lies along the x axis, from x = −13 to x = 13. The second has radius 5.5 and runs parallel to
//! the y axis, from y = −13 to y = 13, with its axis on the line x = 0, z = 7.499995: 5·10⁻⁶ nearer
//! the first's axis than the sum of their radii, so the two overlap to a depth of only 5·10⁻⁶ about
//! the point (0, 0, 2).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -13.0, 13.0, 2.0, 0.0)?;
    let b = rod(s, 1, [0.0, 7.499995], -13.0, 13.0, 5.5, 0.0)?;
    apply(Op::Union, &a, &b)
}
