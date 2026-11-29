//! A square plate from (−20, −20, 0) to (20, 20, 5), and on it a cylindrical boss of radius 8 about
//! the z axis, from z = 5 to z = 17, united with the plate.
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
    let plate = block(s, [-20.0, -20.0, 0.0], [20.0, 20.0, 5.0])?;
    let boss = rod(s, 2, [0.0, 0.0], 5.0, 17.0, 8.0, 0.0)?;
    let both = apply(Op::Union, &plate, &boss)?;
    draft(
        &both,
        &|p| near(libm::hypot(p.x, p.y), 8.0),
        5.0,
        4.0,
        false,
    )
}
