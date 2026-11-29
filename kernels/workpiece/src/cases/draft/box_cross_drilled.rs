//! The box from the origin to (30, 20, 20), drilled right through along x by a hole of radius 4,
//! whose axis is the line y = 10, z = 10. The hole comes out through the faces x = 0 and x = 30, in
//! a circle on each.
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
    let whole = block(s, [0.0; 3], [30.0, 20.0, 20.0])?;
    let bore = rod(s, 0, [10.0, 10.0], -1.0, 31.0, 4.0, 0.0)?;
    let drilled = apply(Op::Cut, &whole, &bore)?;
    draft(
        &drilled,
        &|p| near(p.x, 0.0) || near(p.x, 30.0),
        0.0,
        8.0,
        false,
    )
    .or_else(|_| {
        let mut faces = faces_at(&drilled, |p| near(p.x, 0.0));
        faces.extend(faces_at(&drilled, |p| near(p.x, 30.0)));
        done(drafted(
            &drilled,
            &faces,
            Point3::Z,
            Point3::ZERO,
            8f64.to_radians(),
            false,
        ))
    })
}
