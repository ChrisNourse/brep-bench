//! The plate from (−20, −20, 0) to (20, 20, 5) with a boss of radius 8 on z from z = 5 to 17, its
//! side drafted 4° inward about z = 5.
use crate::sketch::{block, faces_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let plate = block([-20., -20., 0.], [20., 20., 5.])?;
    let boss = prism(&disc([0., 0., 5.], [0., 0., 1.], 8.), 0., 12.)?;
    let solid = combined(&plate, &boss, Op::Union, 0.)?;
    // the boss's cylinder becomes the cone through its foot, its top shrinking to meet it
    let side = faces_through(&solid, &[[8., 0., 11.]])?;
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 5.], angle: 4f64.to_radians(), parted: false };
    Ok(drafted(&solid, &side, &draft, tolerance(solid.size()))?)
}
