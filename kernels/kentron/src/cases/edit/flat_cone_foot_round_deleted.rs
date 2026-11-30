//! A flat solid cone on the z axis, its base the disk of radius 6.5 at z = 0 and its apex at
//! (0, 0, 3.5), the rim where its side meets its base rounded to radius 0.15. The round is
//! deleted: the base runs on outward and the side down until they meet again in the circle of
//! radius 6.5 at z = 0.
use crate::bench::{edge_through, p};
use crate::shared::edit::{corner_round_middle, deleted};
use crate::Refusal;
use kentron::blend;
use kentron::primitives::Cone;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let cone = Cone::new(6.5, 0.0, 3.5).build(m)?;
    let rim = edge_through(m, cone, p(0.0, 6.5, 0.0))?;
    let rounded = blend::fillet(m, cone, &[rim], 0.15)?;
    // The side 3.5r + 6.5z = 22.75, its outward normal (3.5, 6.5)/√54.5, meets the base, its
    // normal down.
    let side = (3.5 / 54.5f64.sqrt(), 6.5 / 54.5f64.sqrt());
    let (r, z) = corner_round_middle((6.5, 0.0), side, (0.0, -1.0), 0.15);
    deleted(m, rounded, &[p(0.0, r, z)])
}
