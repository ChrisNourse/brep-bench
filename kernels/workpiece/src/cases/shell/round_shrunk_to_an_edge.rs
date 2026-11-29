//! The box from the origin to (20, 14, 10) with its four vertical edges rounded to radius 2: a
//! plate whose outline is the 20 × 14 rectangle with its corners rounded to radius 2, 10 high.
//! Shell it inward to a wall 2 thick, open at its top face, z = 10. The outside of the wall is the
//! plate's other faces, its rounds among them, unmoved, and the inside is each of them moved 2
//! inward along its normal, onto the surface offset 2 from it. The moved faces are extended or
//! trimmed where they meet one another, and run on until they meet the surface of an opening, which
//! is left as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let rounded = |s: &mut Scene| {
        let plate = block(s, [0.0; 3], [20.0, 14.0, 10.0])?;
        let upright = pick(&plate, |a, _, b| near(a.x, b.x) && near(a.y, b.y));
        blended(&plate, &upright, &round(2.0), false)
    };
    shell(&rounded(s)?, 2.0, &level(10.0))
}
