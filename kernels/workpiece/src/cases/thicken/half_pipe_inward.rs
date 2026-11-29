//! A sheet: the half of the cylinder of radius 5 about the z axis where y ≥ 0, from z = 0 to z =
//! 10, one curved face bounded by two half circles and two straight lines. Thicken it by 2 toward
//! the axis: to the sheet's concave side, where its moved face is smaller than itself.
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
    let around = |r: f64| move |p: Point3| near(libm::hypot(p.x, p.y), r);
    let whole = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let front = block(s, [-6.0, -6.0, -1.0], [6.0, 0.0, 11.0])?;
    let half = apply(Op::Cut, &whole, &front)?;
    let d = -2.0;
    make(&half, &around(5.0), d, false, false)
}
