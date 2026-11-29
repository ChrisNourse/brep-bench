//! The block from the origin to (40, 30, 15), with a pocket cut into its top: the box from (8, 8,
//! 5) to (32, 22, 15), its four vertical edges rounded to radius 4, open at the block's top face,
//! its floor at z = 5. The pocket's walls are four planes and four quarter cylinders of radius 4
//! about the vertical lines through (12, 12), (28, 12), (28, 18) and (12, 18), each tangent to the
//! planes beside it: concave rounds, seen from the block's material.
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
    let pocketed = |s: &mut Scene, rounded: bool| {
        let whole = block(s, [0.0; 3], [40.0, 30.0, 15.0])?;
        let mut pocket = block(s, [8.0, 8.0, 5.0], [32.0, 22.0, 16.0])?;
        if rounded {
            let corners = pick(&pocket, |a, _, b| near(a.x, b.x) && near(a.y, b.y));
            pocket = blended(&pocket, &corners, &round(4.0), false)?;
        }
        apply(Op::Cut, &whole, &pocket)
    };
    let in_pocket = |p: Point3| p.x > 7.9 && p.x < 32.1 && p.y > 7.9 && p.y < 22.1 && p.z > 4.9;
    sides(&pocketed(s, true)?, 5.0, 5.0, &in_pocket)
}
