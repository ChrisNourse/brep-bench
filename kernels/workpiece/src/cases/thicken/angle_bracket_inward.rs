//! A sheet of two flat faces meeting at a right angle along a crease: the rectangle in the xy plane
//! from (0, 0, 0) to (10, 8, 0), the floor, and the rectangle in the yz plane from (0, 0, 0) to (0,
//! 8, 10), the wall. They share the edge from (0, 0, 0) to (0, 8, 0).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let solid = block(s, [0.0; 3], [10.0, 8.0, 10.0])?;
    let mut faces = faces_at(&solid, |p| near(p.z, 0.0));
    faces.extend(faces_at(&solid, |p| near(p.x, 0.0)));
    let d = -1.0;
    done(thicken(&solid, &faces, d, false, false))
}
