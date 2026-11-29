//! A curved block whose floor is cut by the flat end of a leaning bar turned past it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. What a solid turned about an axis passes
    // through is it where it starts and what its faces sweep where they
    // lead (where the turn moves them outward): on each flat face of the
    // bar that is where a linear function is at least nothing, a flat cut
    // of it, swept along the arc a point of it runs along. The bar starts
    // clear of the block.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (s20, c20) = 20.0_f64.to_radians().sin_cos();
    let (s5, c5) = 5.0_f64.to_radians().sin_cos();
    let (u, v) = (Point3::new(c20, 0.0, -s20), Point3::Y);
    let n = Point3::new(s20, 0.0, c20);
    // The end's sides, turned 5° in its plane, and the bar's length.
    let (along, across) = (u * c5 + v * s5, v * c5 - u * s5);
    let centre = Point3::new(10.0, 0.0, 0.0) + along * 1.5 + n * 1.5;
    let faces = box_faces(centre, [along, across, n], [1.5, 2.0, 1.5]);
    let start = placed(
        &box_along(s, centre, [along, across, n], [1.5, 2.0, 1.5])?,
        &|p| rotation_z((-140.0_f64).to_radians()) * p,
    )?;
    let swept = screw_led_onto(Some(start), &faces, 0.0, -140.0, 140.0)?;
    apply(Op::Cut, &sector, &swept)
}
