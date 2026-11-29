//! A transition piece, as a sheet-metal hood is made, from a square at its foot to an octagon at
//! its top: a loft between two sections with different numbers of corners.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, swept};

pub fn build(_: &mut Scene) -> Built {
    let up = |height: f64,
              sides: Vec<(usize, Vec<f64>, usize)>,
              at: &dyn Fn(f64) -> Vec<(Point2, f64)>| {
        let path = Curve3::line(Point3::ZERO, Point3::new(0.0, 0.0, height))
            .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
        swept(
            "loft",
            &Outline { sides, at },
            &path,
            (0.0, 1.0),
            Point3::Y,
            60.0,
        )
        .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let lines = |n: usize| vec![(1, vec![0.0, 0.0, 1.0, 1.0], 2); n];
    // Around from the side facing -y: a side of the square to
    // the side of the octagon over it, then a corner to a cut
    // side.
    let foot = [(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)];
    let top = [
        (-6.0, -14.0),
        (6.0, -14.0),
        (14.0, -6.0),
        (14.0, 6.0),
        (6.0, 14.0),
        (-6.0, 14.0),
        (-14.0, 6.0),
        (-14.0, -6.0),
    ];
    up(30.0, lines(8), &|f| {
        let at = |k: usize| {
            let (a, b) = (foot[k.div_ceil(2) % 4], top[k % 8]);
            (Point2::new(a.0, a.1).lerp(Point2::new(b.0, b.1), f), 1.0)
        };
        (0..8).flat_map(|k| [at(k), at(k + 1)]).collect()
    })
}
