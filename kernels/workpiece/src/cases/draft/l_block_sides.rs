//! An L-shaped block: the outline through (0, 0), (30, 0), (30, 10), (10, 10), (10, 25) and (0, 25)
//! in the plane z = 0, extruded from z = 0 to z = 12. Its six sides meet along five convex vertical
//! edges and one concave one, through (10, 10).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // The upright faces: those that are not all at one height.
    let upright = |solid: &Solid| -> Vec<usize> {
        (0..solid.faces.len())
            .filter(|&f| {
                let face = &solid.faces[f];
                let mut heights = face.loops.iter().flatten().map(|step| {
                    let uv = solid.start(step);
                    face.surface.point_at(uv.x, uv.y).z
                });
                let first = heights.next().unwrap_or(0.0);
                heights.any(|z| !near(z, first))
            })
            .collect()
    };
    let sides = |solid: &Solid, neutral: f64, degrees: f64, of: &dyn Fn(Point3) -> bool| {
        let faces: Vec<usize> = upright(solid)
            .into_iter()
            .filter(|f| faces_at(solid, of).contains(f))
            .collect();
        let from = Point3::new(0.0, 0.0, neutral);
        done(drafted(
            solid,
            &faces,
            Point3::Z,
            from,
            degrees.to_radians(),
            false,
        ))
    };
    let all = |_: Point3| true;
    let long = block(s, [0.0, 0.0, 0.0], [30.0, 10.0, 12.0])?;
    let short = block(s, [0.0, 10.0, 0.0], [10.0, 25.0, 12.0])?;
    sides(&apply(Op::Union, &long, &short)?, 0.0, 6.0, &all)
}
