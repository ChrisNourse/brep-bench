//! A block, the box from the origin to (40, 30, 10), with the edge where its top, z = 10, meets its
//! back, y = 30, rounded to radius 3: the round is a quarter cylinder whose axis is the line y =
//! 27, z = 7, tangent to the top along y = 27 and to the back along z = 7.
use crate::prelude::*;
use workpiece_shape::faces_moved;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let up = Point3::new(0.0, 0.0, 6.0);
    let block = block(s, [0.0; 3], [40.0, 30.0, 10.0])?;
    let edge = pick(&block, |a, _, b| {
        near(a.z, 10.0) && near(b.z, 10.0) && near(a.y, 30.0) && near(b.y, 30.0)
    });
    let rounded = blended(&block, &edge, &round(3.0), false)?;
    // The top, and the round with it.
    let mut carried = faces_at(&rounded, |p| near(p.z, 10.0));
    carried.extend(faces_at(&rounded, |p| {
        near(libm::hypot(p.y - 27.0, p.z - 7.0), 3.0)
    }));
    done(faces_moved(&rounded, &carried, up))
}
