//! An L-shaped plate: its outline in the xy plane is the polygon through (0, 0), (20, 0), (20, 5),
//! (5, 5), (5, 15) and (0, 15), extruded 8 along +z. Its one concave edge is the vertical line x =
//! 5, y = 5. Shell it inward to a wall 1 thick, open at its top face, z = 8, the wall being every
//! point of the plate within 1 of its faces other than the top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    shell(&l_plate(s)?, 1.0, &level(8.0))
}
