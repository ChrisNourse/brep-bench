//! A cylinder of radius 10 about the z axis, from z = 0 to z = 20. Split its side at the parting
//! line, its circle at z = 10, as a part made in a two-piece mold is, and draft each half by 3°
//! away from the parting line, about the neutral plane z = 10: the upper half with the pull
//! direction +z, so that it leans inward as it rises, and the lower half with the pull direction
//! −z, so that it leans inward as it falls. Each half becomes a cone through the circle at z = 10.
//! The two ends are not drafted; each shrinks to meet its cone.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let draft =
        |solid: &Solid, at: &dyn Fn(Point3) -> bool, neutral: f64, degrees: f64, both: bool| {
            let faces = faces_at(solid, at);
            if faces.is_empty() {
                return Err(Grade::Crashed("setup: no face to draft was found".into()));
            }
            let from = Point3::new(0.0, 0.0, neutral);
            done(drafted(
                solid,
                &faces,
                Point3::Z,
                from,
                degrees.to_radians(),
                both,
            ))
        };
    let solid = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 10.0, 0.0)?;
    draft(
        &solid,
        &|p| near(libm::hypot(p.x, p.y), 10.0),
        10.0,
        3.0,
        true,
    )
}
