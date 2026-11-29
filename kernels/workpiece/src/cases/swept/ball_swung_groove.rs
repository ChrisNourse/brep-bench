//! A block, the box from (−6, −6, −8) to (18, 18, 0), with a curved groove cut into its top face by
//! a ball. The ball has radius 3 and its center starts at (12, 0, 0), on the top face, so it is
//! half sunk in the block. It swings a quarter turn about the z axis, right-handed (from +x toward
//! +y), so that its center ends at (0, 12, 0); its center stays in the top face all the way. Cut
//! from the block everything the ball passes through.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let curve = |made: Result<Curve3, _>| made.map_err(|_| Grade::Crashed("setup: a path".into()));
    // The tube a ball of `radius` leaves along `path`.
    let tube = |path: &Curve3, radius: f64, size: f64| {
        let (sides, points) = circle(Point2::ZERO, radius);
        let at = steady(&points);
        done(swept(
            "tube",
            &Outline { sides, at: &at },
            path,
            path.domain(),
            Point3::Z,
            size,
        ))
    };
    let skew = rotation(Point3::new(1.0, 2.0, 3.0).normalize(), 1.0);
    // A block less the tube along `path` and the ball at each of its ends.
    let grooved = |s: &mut Scene, lo: [f64; 3], hi: [f64; 3], path: &Curve3, radius: f64| {
        let (a, b) = path.domain();
        let mut left = block(s, lo, hi)?;
        left = apply(Op::Cut, &left, &tube(path, radius, 80.0)?)?;
        for t in [a, b] {
            left = apply(
                Op::Cut,
                &left,
                &ball(s, path.point_at(t).to_array(), radius, skew)?,
            )?;
        }
        Ok(left)
    };
    let path = curve(Curve3::new(
        2,
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vec![
            Point3::new(12.0, 0.0, 0.0),
            Point3::new(12.0, 12.0, 0.0),
            Point3::new(0.0, 12.0, 0.0),
        ],
        Some(vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]),
    ))?;
    grooved(s, [-6.0, -6.0, -8.0], [18.0, 18.0, 0.0], &path, 3.0)
}
