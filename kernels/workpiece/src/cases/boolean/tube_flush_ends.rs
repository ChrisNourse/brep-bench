//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Cut from it a cylinder of radius 3
//! on the same axis that also runs exactly from z = 0 to z = 10. The ends of the cutting cylinder
//! lie in the ends of the first.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let (from, to) = (0.0, 10.0);
    let b = rod(s, 2, [0.0, 0.0], from, to, 3.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
