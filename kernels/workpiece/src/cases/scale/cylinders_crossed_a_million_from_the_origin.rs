//! The solid common to two cylinders of radius 3 and length 20 that cross at right angles a million
//! from the origin: a Steinmetz bicylinder. Both are centered on c = (600000, −800000, 0); the axis
//! of the first runs along (2, 3, 6)/7, the axis of the second along (3, −6, 2)/7, so each runs
//! from c − 10u to c + 10u along its own direction u, and the two axes meet at c square to each
//! other. Neither cylinder's end is reached.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // A cylinder of radius 3 from c − 10u to c + 10u.
    let c = Point3::new(600000.0, -800000.0, 0.0);
    let along = |s: &mut Scene, u: Point3| {
        let u = u.normalize();
        let base = c - u * 10.0;
        setup(s.cylinder(
            base.into(),
            3.0,
            20.0,
            DQuat::from_rotation_arc(Point3::Z, u),
        ))
    };
    let a = along(s, Point3::new(2.0, 3.0, 6.0))?;
    let b = along(s, Point3::new(3.0, -6.0, 2.0))?;
    apply(Op::Intersect, &a, &b)
}
