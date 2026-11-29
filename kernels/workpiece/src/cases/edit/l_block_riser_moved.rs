//! An L-block: the polygon through (x, z) = (0, 0), (40, 0), (40, 10), (15, 10), (15, 30), (0, 30)
//! in the plane y = 0, extruded along +y to y = 20. So it has a foot 40 long and 10 tall, and an
//! upright 15 thick and 30 tall at its end x = 0. The upright's face x = 15, from z = 10 to z = 30,
//! is the riser; it meets the foot's top, z = 10, in a concave edge.
use crate::prelude::*;
use workpiece_shape::faces_moved;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let foot = block(s, [0.0, 0.0, 0.0], [40.0, 20.0, 10.0])?;
    let upright = block(s, [0.0, 0.0, 10.0], [15.0, 20.0, 30.0])?;
    let l = apply(Op::Union, &foot, &upright)?;
    let riser = faces_at(&l, |p| near(p.x, 15.0));
    done(faces_moved(&l, &riser, Point3::new(10.0, 0.0, 0.0)))
}
