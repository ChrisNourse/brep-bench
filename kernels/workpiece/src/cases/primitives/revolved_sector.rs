//! In the xz plane, take the rectangle with x from 6 to 10 and z from 0 to 4. Revolve it 90° about
//! the z axis, right-handed: from +x toward +y.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let washer = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[6.0, 0.0], [10.0, 0.0], [10.0, 4.0], [6.0, 4.0]],
        None,
        None,
    ))?;
    let quarter = block(s, [0.0, 0.0, -1.0], [11.0, 11.0, 5.0])?;
    apply(Op::Intersect, &washer, &quarter)
}
