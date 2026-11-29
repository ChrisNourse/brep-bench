//! The box from the origin to (30, 20, 10), with its four vertical edges rounded to radius 4: its
//! sides are four planes and four quarter cylinders of radius 4, about the vertical lines through
//! (4, 4), (26, 4), (26, 16) and (4, 16), each tangent to the planes beside it.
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
    let whole = block(s, [0.0; 3], [30.0, 20.0, 10.0])?;
    let corners = pick(&whole, |a, _, b| near(a.x, b.x) && near(a.y, b.y));
    sides(
        &blended(&whole, &corners, &round(4.0), false)?,
        0.0,
        5.0,
        &all,
    )
}
