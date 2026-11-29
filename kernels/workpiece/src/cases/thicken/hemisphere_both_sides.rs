//! A sheet: the upper half of the sphere of radius 5 about the origin, where z ≥ 0, one face
//! bounded by its equator, the circle of radius 5 in the xy plane. Thicken it by 1 to each side, so
//! that it is 2 thick in all with the sheet in its middle.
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
    let on_ball = |r: f64| move |p: Point3| near(p.length(), r);
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-6.0, -6.0, -6.0], [6.0, 6.0, 0.0])?;
    let half = apply(Op::Cut, &whole, &below)?;
    make(&half, &on_ball(5.0), 1.0, true, false)
}
