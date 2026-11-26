//! A creased sheet, the floor from (0, 0, 0) to (10, 8, 0) and the wall through (0, 0, 0),
//! (0, 8, 0), (5, 8, 5√3) and (5, 0, 5√3), rising from the floor's edge along the y axis at 60°
//! and leaning over it, thickened by 1 to the outside of the crease (below the floor, above the
//! wall), the moved faces extended until they meet: a V 1 thick, its corner sharp.
use crate::bench::{p, v};
use crate::shared::thicken::thickened;
use crate::Refusal;
use kentron::offset::Join;
use kentron::topology::{Model, Shape};
use kentron::{make, sweep};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let top = p(5.0, 0.0, 5.0 * 3f64.sqrt());
    let floor = make::edge_between(m, p(10.0, 0.0, 0.0), p(0.0, 0.0, 0.0))?;
    let wall = make::edge_between(m, p(0.0, 0.0, 0.0), top)?;
    let crease = make::wire(m, &[floor, wall])?;
    let sheet = sweep::extrude(m, crease, v(0.0, 8.0, 0.0))?.shape;
    // swept along +y, the floor's normal is +z and the wall's (√3, 0, −1)/2, both into the crease:
    // outside is a negative distance
    thickened(m, sheet, -1.0, Join::Intersection)
}
