//! A hub with a stop, and a rib turned around the hub until it meets the stop. Angles about the z
//! axis are measured from +x, turning toward +y.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, polygon, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let lumps = |solid: &Solid| solid.lumps().map_err(|why| Grade::Refused(why.to_string()));
    // The lump of `solid` with a corner where `there` says.
    let lump_at = |solid: &Solid, there: &dyn Fn(Point3) -> bool| -> Built {
        lumps(solid)?
            .into_iter()
            .find(|lump| lump.vertices.iter().any(|v| there(v.point)))
            .ok_or_else(|| Grade::Refused("nothing lies ahead to stop at".into()))
    };
    // A prism over the polygon `corners` in the xy plane, between two
    // heights.
    let prism = |corners: &[Point2], from: f64, to: f64, id: &str| -> Built {
        let path = Curve3::line(Point3::new(0.0, 0.0, from), Point3::new(0.0, 0.0, to))
            .map_err(|_| Grade::Crashed("setup: a path".into()))?;
        let (sides, points) = polygon(corners);
        let at = steady(&points);
        swept(
            id,
            &Outline { sides, at: &at },
            &path,
            (0.0, 1.0),
            Point3::Y,
            100.0,
        )
        .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let ray = |degrees: f64, far: f64| from_angle(degrees.to_radians()) * far;
    let hub = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 10.0, 0.0)?;
    let reach = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 25.0, 0.2)?;
    let between = prism(
        &[Point2::ZERO, ray(120.0, 60.0), ray(135.0, 60.0)],
        -1.0,
        11.0,
        "wedge",
    )?;
    let stop = apply(Op::Intersect, &reach, &between)?;
    let body = apply(Op::Union, &hub, &stop)?;
    // The rib, turned on past the stop.
    let disk = rod(s, 2, [0.0, 0.0], 0.0, 4.0, 20.0, 0.4)?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, 5.0, 5.0, 0.6)?;
    let ring = apply(Op::Cut, &disk, &bore)?;
    let turned = prism(
        &[
            Point2::ZERO,
            ray(0.0, 60.0),
            ray(45.0, 80.0),
            ray(90.0, 60.0),
            ray(128.0, 60.0),
        ],
        -1.0,
        5.0,
        "turned",
    )?;
    let rib = apply(Op::Intersect, &ring, &turned)?;
    let rest = apply(Op::Cut, &rib, &body)?;
    let first = lump_at(&rest, &|p| near(p.y, 0.0) && p.x > 1.0)?;
    apply(Op::Union, &body, &first)
}
