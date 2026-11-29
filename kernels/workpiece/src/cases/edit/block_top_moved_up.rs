//! A block, the box from the origin to (40, 30, 10), drilled right through along z by a hole of
//! radius 5 whose axis is the vertical line through (20, 15).
use crate::prelude::*;
use workpiece_shape::faces_moved;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let drilled = |s: &mut Scene, height: f64| {
        let block = block(s, [0.0; 3], [40.0, 30.0, height])?;
        let bore = rod(s, 2, [20.0, 15.0], -1.0, height + 1.0, 5.0, 0.0)?;
        apply(Op::Cut, &block, &bore)
    };
    let up = Point3::new(0.0, 0.0, 6.0);
    let block = drilled(s, 10.0)?;
    let top = faces_at(&block, |p| near(p.z, 10.0));
    done(faces_moved(&block, &top, up))
}
