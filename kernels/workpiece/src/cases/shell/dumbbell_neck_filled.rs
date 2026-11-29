//! A dumbbell-shaped plate: its outline in the xy plane is the polygon through (0, 0), (10, 0),
//! (10, 4), (14, 4), (14, 0), (24, 0), (24, 10), (14, 10), (14, 6), (10, 6), (10, 10) and (0, 10),
//! two 10 × 10 squares joined by a neck 4 long and 2 wide, extruded 6 along +z. Shell it inward to
//! a wall 1.5 thick, open at its top face, z = 6: the wall is every point of the plate within 1.5
//! of its faces other than the top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let left = block(s, [0.0; 3], [10.0, 10.0, 6.0])?;
    let neck = block(s, [10.0, 4.0, 0.0], [14.0, 6.0, 6.0])?;
    let right = block(s, [14.0, 0.0, 0.0], [24.0, 10.0, 6.0])?;
    let both = apply(Op::Union, &left, &neck)?;
    shell(&apply(Op::Union, &both, &right)?, 1.5, &level(6.0))
}
