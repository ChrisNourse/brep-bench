//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Shell it inward to a wall 1 thick,
//! open at its curved side. The outside of the wall is its two end faces, unmoved, and the inside
//! is each of them moved 1 inward along its normal, onto the surface offset 1 from it. The moved
//! faces are extended or trimmed where they meet one another, and run on until they meet the
//! surface of an opening, which is left as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let solid = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let ends: Vec<usize> = [0.0, 10.0]
        .into_iter()
        .flat_map(|z| faces_at(&solid, level(z)))
        .collect();
    let open: Vec<usize> = (0..solid.faces.len())
        .filter(|f| !ends.contains(f))
        .collect();
    done(thickened(&solid, -1.0, Some(&open), false))
}
