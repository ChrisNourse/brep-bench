//! The box from the origin to (30, 20, 10), its vertical edges rounded to 4, its eight sides
//! drafted 5° inward about z = 0, the rounds becoming cones.
use crate::sketch::{faces_through, rounded_rectangle};
use cad_kernel::build::prism;
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> Result<Brep, String> {
    let solid = prism(&rounded_rectangle([0., 0.], [30., 20.], 4., 0.), 0., 10.)?;
    // its four planes, then its four quarter cylinders, each through the point 45° round it
    let d = 4. * (1. - FRAC_1_SQRT_2);
    let sides = faces_through(&solid, &[[15., 0., 5.], [30., 10., 5.], [15., 20., 5.], [0., 10., 5.],
        [30. - d, d, 5.], [30. - d, 20. - d, 5.], [d, 20. - d, 5.], [d, d, 5.]])?;
    // each quarter cylinder becomes the quarter cone through its foot, tangent still to the
    // drafted planes beside it
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 5f64.to_radians(), parted: false };
    Ok(drafted(&solid, &sides, &draft, tolerance(solid.size()))?)
}
