//! The box from the origin to (30, 20, 20) drilled along x by a hole of radius 4 on y = 10,
//! z = 10, its faces x = 0 and x = 30 then drafted 8° inward about z = 0.
use crate::sketch::{block, faces_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the drill runs past both ends
    let drill = prism(&disc([-1., 10., 10.], [1., 0., 0.], 4.), 0., 32.)?;
    let solid = combined(&block([0., 0., 0.], [30., 20., 20.])?, &drill, Op::Cut, 0.)?;
    // the hole's wall, round the ends, is trimmed by them where they lean: it comes out in ellipses
    let ends = faces_through(&solid, &[[0., 2., 2.], [30., 2., 2.]])?;
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 8f64.to_radians(), parted: false };
    Ok(drafted(&solid, &ends, &draft, tolerance(solid.size()))?)
}
