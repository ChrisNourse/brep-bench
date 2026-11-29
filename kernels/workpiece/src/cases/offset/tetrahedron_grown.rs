//! The regular tetrahedron with corners (3, 3, 3), (3, −3, −3), (−3, 3, −3) and (−3, −3, 3), whose
//! edges are 6√2 long, grown by 1: the solid of every point within 1 of the tetrahedron.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    // A block, cut back to the plane of each of the four faces.
    let mut solid = block(s, [-7.0; 3], [7.0; 3])?;
    for corner in [
        [3.0, 3.0, 3.0],
        [3.0, -3.0, -3.0],
        [-3.0, 3.0, -3.0],
        [-3.0, -3.0, 3.0],
    ] {
        let corner = Point3::from_array(corner);
        let [_, behind] = workpiece_shape::halves(&solid, -corner / 3.0, -corner)
            .map_err(|why| Grade::Crashed(format!("setup: {why:#}")))?;
        solid = behind;
    }
    grown(&solid, 1.0)
}
