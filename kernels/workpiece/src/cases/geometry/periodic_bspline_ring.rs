//! A ring about the z axis, its section a closed, periodic B-spline curve turned a whole turn about
//! the axis.
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    // The periodic uniform quadratic B-spline on the polygon `corners`
    // as its parabolic arcs: each from the middle of a side, by the
    // corner, to the middle of the next side.
    let rounded = |corners: [Point2; 4]| -> [[Point2; 3]; 4] {
        std::array::from_fn(|k| {
            let (before, corner, after) = (corners[(k + 3) % 4], corners[k], corners[(k + 1) % 4]);
            [(before + corner) / 2.0, corner, (corner + after) / 2.0]
        })
    };
    let arcs = rounded([
        Point2::new(13.0, 3.0),
        Point2::new(7.0, 3.0),
        Point2::new(7.0, -3.0),
        Point2::new(13.0, -3.0),
    ]);
    let pieces = arcs.map(|[_, corner, to]| {
        let piece = Piece::Spline {
            between: vec![corner.to_array()],
            degree: 2,
            knots: Vec::new(),
            weights: Vec::new(),
        };
        (piece, to.to_array())
    });
    turned(s, arcs[0][0].to_array(), &pieces)
}
