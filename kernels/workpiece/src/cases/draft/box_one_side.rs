//! The box from the origin to (20, 12, 10). Draft one of its sides, x = 20, by 10°, with the pull
//! direction +z and the neutral plane z = 0: the side turns about its bottom edge, the line x = 20,
//! z = 0, until it leans 10° from the z direction, inward (toward −x) as it rises. No other face is
//! drafted. The top and the sides y = 0 and y = 12 are trimmed to the drafted side.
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
    draft(
        &block(s, [0.0; 3], [20.0, 12.0, 10.0])?,
        &|p| near(p.x, 20.0),
        0.0,
        10.0,
        false,
    )
}
