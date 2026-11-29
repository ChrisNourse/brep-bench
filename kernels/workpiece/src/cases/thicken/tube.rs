//! A sheet: the whole cylinder of radius 5 about the z axis from z = 0 to z = 10, one face that
//! closes around on itself, bounded only by its two circles, at z = 0 and z = 10. A kernel may
//! store the face with a seam where its parameter wraps around; the seam is no edge of the sheet,
//! and leaves no wall. Thicken it by 1 away from the axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let make = |solid: &Solid, at: &dyn Fn(Point3) -> bool, d: f64, both: bool, sharp: bool| {
        let faces = faces_at(solid, at);
        if faces.is_empty() {
            return Err(Grade::Crashed(
                "setup: no face of the sheet was found".into(),
            ));
        }
        done(thicken(solid, &faces, d, both, sharp))
    };
    let around = |r: f64| move |p: Point3| near(libm::hypot(p.x, p.y), r);
    make(
        &rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?,
        &around(5.0),
        1.0,
        false,
        false,
    )
}
