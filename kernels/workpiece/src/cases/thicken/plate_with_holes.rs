//! A sheet: the square in the xy plane from (−10, −10, 0) to (10, 10, 0), with two round holes of
//! radius 3 through it, centered on (−5, 0, 0) and (5, 0, 0). It is one flat face, bounded by the
//! square and the two circles. Thicken it by 1 to each side, so that it is 2 thick in all with the
//! sheet in its middle.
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
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 5.0])?;
    let left = rod(s, 2, [-5.0, 0.0], -1.0, 6.0, 3.0, 0.0)?;
    let right = rod(s, 2, [5.0, 0.0], -1.0, 6.0, 3.0, 0.0)?;
    let once = apply(Op::Cut, &plate, &left)?;
    make(
        &apply(Op::Cut, &once, &right)?,
        &|p| near(p.z, 0.0),
        1.0,
        true,
        false,
    )
}
