//! A ball of radius 5 centered on the origin, with a hole of radius 3 bored right through it along
//! the z axis: `boolean/napkin-ring` again. The hole's wall meets the sphere in two circles of
//! radius 3, at z = 4 and z = −4, the rims of the ring.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let lean = DQuat::from_rotation_arc(Point3::Z, Point3::new(3.1, 0.0, 4.0).normalize());
    let a = ball(s, [0.0; 3], 5.0, lean)?;
    let b = rod(s, 2, [0.0, 0.0], -6.0, 6.0, 3.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
