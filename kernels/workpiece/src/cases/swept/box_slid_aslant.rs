//! The solid a box fills as it slides along a straight line without turning. The box starts as the
//! box from (0, 0, 0) to (10, 6, 4) and slides along the vector (8, 5, 3), ending as the box from
//! (8, 5, 3) to (18, 11, 7). Make the solid of everything the box passes through.
use crate::prelude::*;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::along_path;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let curve = |made: Result<Curve3, _>| made.map_err(|_| Grade::Crashed("setup: a path".into()));
    // The box, and what each of the three faces that lead
    // passes through.
    let slide = Point3::new(8.0, 5.0, 3.0);
    let path = [curve(Curve3::line(Point3::ZERO, slide))?];
    let mut all = block(s, [0.0; 3], [10.0, 6.0, 4.0])?;
    let size = Point3::new(10.0, 6.0, 4.0);
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let corner = |i: f64, j: f64| {
            let mut p = Point3::ZERO;
            p[axis] = size[axis];
            p[a] = size[a] * i;
            p[b] = size[b] * j;
            p
        };
        let corners = [
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ];
        let mut outline = Vec::new();
        for k in 0..4 {
            outline.push(curve(Curve3::line(corners[k], corners[(k + 1) % 4]))?);
        }
        let up = if axis == 2 { Point3::X } else { Point3::Z };
        let prism = done(along_path(
            &format!("led{axis}"),
            &outline,
            &path,
            false,
            up,
            0.0,
            1.0,
        ))?;
        all = apply(Op::Union, &all, &prism)?;
    }
    Ok(all)
}
