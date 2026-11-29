//! A solid cone on the z axis: its base the disk of radius 5 in the xy plane centered on the
//! origin, its apex at (0, 0, 10). Cut away everything on the side x < 0 of the yz plane. What is
//! left is the half cone on the side of +x: half its side, half its base, and the triangle with
//! corners (0, −5, 0), (0, 5, 0) and (0, 0, 10) where it was cut.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // What of `solid` is behind the plane through `at` across `normal`.
    let behind = |solid: &Solid, at: [f64; 3], normal: [f64; 3]| -> Built {
        let halves =
            workpiece_shape::halves(solid, Point3::from_array(at), Point3::from_array(normal));
        halves
            .map(|[_, behind]| behind)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let cone = |s: &mut Scene, radius: f64, height: f64| {
        setup(s.turned(
            [0.0; 3],
            upright(),
            &[[0.0, 0.0], [radius, 0.0], [0.0, height]],
            None,
            None,
        ))
    };
    let cone = cone(s, 5.0, 10.0)?;
    behind(&cone, [0.0; 3], [-1.0, 0.0, 0.0])
}
