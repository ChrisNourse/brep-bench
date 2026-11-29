//! A sheet: the rectangle in the xy plane from (0, 0, 0) to (10, 8, 0), a single flat face with no
//! solid behind it. Thicken it by 2 to its +z side.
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
    let solid = block(s, [0.0; 3], [10.0, 8.0, 5.0])?;
    make(&solid, &|p| near(p.z, 0.0), -2.0, false, false)
}
