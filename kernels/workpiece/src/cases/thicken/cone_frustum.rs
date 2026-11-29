//! A sheet: the side of the cone frustum about the z axis whose radius runs from 6 at z = 0 to 3 at
//! z = 4 (5 along its slant), one face bounded by those two circles. Thicken it by 1 along its
//! normal away from the axis. That normal leans up: in a section through the axis it is (4/5, 3/5),
//! 4/5 outward and 3/5 up.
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
    let solid = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[0.0, 0.0], [6.0, 0.0], [3.0, 4.0], [0.0, 4.0]],
        None,
        None,
    ))?;
    make(
        &solid,
        &|p| near(libm::hypot(p.x, p.y), 6.0 - 0.75 * p.z) && libm::hypot(p.x, p.y) > 2.9,
        1.0,
        false,
        false,
    )
}
