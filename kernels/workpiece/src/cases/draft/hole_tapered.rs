//! The block from (−15, −15, 0) to (15, 15, 20), bored right through along the z axis by a hole of
//! radius 6.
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
    let whole = block(s, [-15.0, -15.0, 0.0], [15.0, 15.0, 20.0])?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, 21.0, 6.0, 0.0)?;
    draft(
        &apply(Op::Cut, &whole, &bore)?,
        &|p| near(libm::hypot(p.x, p.y), 6.0),
        0.0,
        3.0,
        false,
    )
}
