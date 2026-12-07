//! The block from (−10, −10, 0) to (10, 10, 10) with a blind bore of radius 3 down its z axis from
//! the top to a flat floor at z = 2, grown by 4, more than the bore's radius: the bore fills, and a
//! dimple stays over its mouth.
//!
//! Parameterized (a prototype): the block's length, width and height, the round on its twelve
//! edges, the bore's diameter and depth, and the growth, each from `BREP_BENCH_PARAMS` where given.
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::tolerance;
use cad_kernel::offset::{grown, Join};
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 20.), param("height", 10.));
    let (fillet, radius) = (param("fillet", 0.), param("diameter", 6.) / 2.);
    let (depth, growth) = (param("depth", 8.), param("growth", 4.));
    let mut solid = block([-length / 2., -width / 2., 0.], [length / 2., width / 2., height])?;
    if fillet > 0. {
        let edges: Vec<usize> = (0..solid.edges().len()).collect();
        solid = rounded(&solid, &edges, fillet, tolerance(solid.size()))?;
    }
    let floor = height - depth;
    // the drill runs from the floor on 1 past the top, so its top cuts nothing
    let drill = prism(&disc([0., 0., floor], [0., 0., 1.], radius), 0., depth + 1.)?;
    Ok(grown(&combined(&solid, &drill, Op::Cut, 0.)?, growth, Join::Round)?)
}
