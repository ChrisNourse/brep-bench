//! A sheet: the parabolic cylinder z = x²/8 for −4 ≤ x ≤ 4 and 0 ≤ y ≤ 10, made as a B-spline
//! surface: of degree 2 in u and 1 in v, with no interior knots (u and v each from 0 to 1, their
//! end knots of full multiplicity), all weights 1, and control points (−4, y, 2), (0, y, −2) and
//! (4, y, 2) in u, for y = 0 and y = 10 in v. Its quadratic Bézier is exactly the parabola, with x
//! running evenly in u. It is one face, bounded by two parabolic arcs, at y = 0 and y = 10, and two
//! straight lines, at x = −4 and x = 4.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let make = |solid: &Solid, at: &dyn Fn(Point3) -> bool, d: f64, both: bool, sharp: bool| {
        let faces = faces_at(solid, at);
        if faces.is_empty() {
            return Err(Grade::Crashed(
                "setup: no face of the sheet was found".into(),
            ));
        }
        done(thicken(solid, &faces, d, both, sharp))
    };
    use workpiece_core::math::Point2;
    use workpiece_core::world::topo::Curve3;
    use workpiece_shape::swept::{Outline, steady, swept};
    // What is over the parabola, under a roof: its underside is
    // the sheet.
    let line = (1, vec![0.0, 0.0, 1.0, 1.0], 2);
    let sides = vec![
        (2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 3),
        line.clone(),
        line,
    ];
    let p = |x: f64, z: f64| (Point2::new(x, z), 1.0);
    let points = [
        p(-4.0, 2.0),
        p(0.0, -2.0),
        p(4.0, 2.0),
        p(4.0, 2.0),
        p(0.0, 6.0),
        p(0.0, 6.0),
        p(-4.0, 2.0),
    ];
    let at = steady(&points);
    let path = Curve3::line(Point3::ZERO, Point3::new(0.0, 10.0, 0.0))
        .map_err(|_| Grade::Crashed("setup: a path".into()))?;
    let over = done(swept(
        "trough",
        &Outline { sides, at: &at },
        &path,
        (0.0, 1.0),
        Point3::Z,
        30.0,
    ))?;
    make(&over, &|p| near(p.z, p.x * p.x / 8.0), -1.0, false, false)
}
