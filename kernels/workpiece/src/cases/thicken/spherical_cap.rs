//! A sheet: the cap of the sphere of radius 10 about the origin where z ≥ 6, one face bounded by
//! the circle of radius 8 at z = 6. Thicken it by 2 away from the sphere's center.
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
    let whole = ball(s, [0.0; 3], 10.0, ID)?;
    let below = block(s, [-11.0, -11.0, -11.0], [11.0, 11.0, 6.0])?;
    make(
        &apply(Op::Cut, &whole, &below)?,
        &on_ball(10.0),
        2.0,
        false,
        false,
    )
}
