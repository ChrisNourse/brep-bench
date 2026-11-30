//! The block from the origin to (40, 30, 15) less the pocket from (8, 8, 5) to (32, 22, 15), its
//! walls drafted 5° about z = 5 so that it widens toward its opening.
use crate::sketch::{block, faces_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the pocket runs out past the top
    let solid = combined(&block([0., 0., 0.], [40., 30., 15.])?, &block([8., 8., 5.], [32., 22., 16.])?, Op::Cut, 0.)?;
    let walls = faces_through(&solid, &[[8., 15., 10.], [32., 15., 10.], [20., 8., 10.], [20., 22., 10.]])?;
    // each wall faces the pocket's middle, so leaning it into the material as it rises widens the
    // pocket, the opening in the top growing to meet the walls
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 5.], angle: 5f64.to_radians(), parted: false };
    Ok(drafted(&solid, &walls, &draft, tolerance(solid.size()))?)
}
