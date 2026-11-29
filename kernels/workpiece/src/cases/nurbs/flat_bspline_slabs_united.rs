//! Two slabs united, touching along the plane z = 4, where each has a face that is a B-spline patch
//! lying flat in that plane. The two patches are parametrised differently, and they overlap in
//! part.
use crate::misc::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // Each slab everything between its flat patch and its far plane.
    let (x, y) = ([0.0, 2.0, 7.0, 10.0], [0.0, 4.0, 5.0, 10.0]);
    let top = bezier_patch((3, 3), &|i, j| Point3::new(x[i], y[j], 4.0))?;
    let first = under_to(&top, Point3::ZERO, Point3::Z)?;
    let (x, y) = ([5.0, 12.0, 15.0], [3.0, 4.0, 13.0]);
    let bottom = bezier_patch((2, 2), &|i, j| Point3::new(x[i], y[j], 4.0))?;
    let second = under_to(&bottom, Point3::new(0.0, 0.0, 7.0), -Point3::Z)?;
    apply(Op::Union, &first, &second)
}
