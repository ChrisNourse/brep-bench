//! A sheet: the torus about the z axis, centered on the origin, whose tube has radius 2 about a
//! middle circle of radius 6, and of its surface only the inner half: the points of it no farther
//! than 6 from the z axis. It is one face, saddle-shaped everywhere, bounded by the circles of
//! radius 6 at z = 2 and z = −2, the top and bottom of the tube. Thicken it by 1 away from the
//! middle circle, toward the z axis.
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
    let whole = torus(s, 6.0, 2.0, 0.0)?;
    let core = rod(s, 2, [0.0, 0.0], -3.0, 3.0, 6.0, 0.0)?;
    let inner = apply(Op::Intersect, &whole, &core)?;
    make(
        &inner,
        &|p| libm::hypot(p.x, p.y) < 6.0 - 1e-6 || near(p.z.abs(), 2.0),
        1.0,
        false,
        false,
    )
}
