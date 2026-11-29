//! The box from the origin to (20, 12, 10). Draft its four sides by 5° the other way, with the pull
//! direction +z and the neutral plane z = 0, the plane of its floor: each side turns about the line
//! where it meets z = 0 until it leans 5° from the z direction, outward as it rises (a negative
//! draft, as on the walls of a part that must come out of its mold downward). The floor and the top
//! are not drafted; the top grows to meet the drafted sides.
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
    sides(&block(s, [0.0; 3], [20.0, 12.0, 10.0])?, 0.0, -5.0, &all)
}
