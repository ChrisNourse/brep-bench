//! A sheet with no boundary: the sphere of radius 5 about the origin as a surface alone, one closed
//! face with no solid inside it. Thicken it by 1 outward, away from its center.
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
    make(&ball(s, [0.0; 3], 5.0, ID)?, &|_| true, 1.0, false, false)
}
