//! An L-shaped plate: its outline in the xy plane is the polygon through (0, 0), (20, 0), (20, 5),
//! (5, 5), (5, 15) and (0, 15), extruded 8 along +z. Its one concave edge is the vertical line x =
//! 5, y = 5. Shell it inward to a wall 1 thick, open at its top face, z = 8. The outside of the
//! wall is the plate's other faces, unmoved, and the inside is each of them moved 1 inward along
//! its normal, onto the surface offset 1 from it. The moved faces are extended or trimmed where
//! they meet one another, and run on until they meet the surface of an opening, which is left as a
//! rim between the outside and the inside. Here every pair of moved faces is extended until they
//! meet, the concave edge included, so that no round is added.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let solid = l_plate(s)?;
    let top = faces_at(&solid, level(8.0));
    done(thickened(&solid, -1.0, Some(&top), true))
}
