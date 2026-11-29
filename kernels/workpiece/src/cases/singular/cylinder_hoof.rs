//! A cylinder of radius 5 on the z axis, from z = −1 to z = 10, cut by two planes: keep the part
//! above the plane z = 0 and below the plane z = x tan 30°, which meets the first along the y axis
//! and rises toward +x.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // What of `solid` is behind the plane through `at` across `normal`.
    let behind = |solid: &Solid, at: Point3, normal: Point3| -> Built {
        workpiece_shape::halves(solid, at, normal)
            .map(|[_, behind]| behind)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let rod = rod(s, 2, [0.0, 0.0], -1.0, 10.0, 5.0, 0.0)?;
    let above = behind(&rod, Point3::ZERO, -Point3::Z)?;
    let tan = libm::tan(30.0_f64.to_radians());
    behind(&above, Point3::ZERO, Point3::new(-tan, 0.0, 1.0))
}
