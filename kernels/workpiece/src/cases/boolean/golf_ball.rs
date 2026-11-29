//! A ball of radius 10 centered on the origin, with 62 dimples. Each dimple is cut by a ball of
//! radius 1.2 whose center is 10.6 from the origin, along one of 62 directions: toward the 12
//! vertices, the 30 midpoints of the edges and the 20 centers of the faces of a regular icosahedron
//! centered on the origin. Take the icosahedron whose vertices are (0, ±1, ±φ), (±1, ±φ, 0) and
//! (±φ, 0, ±1), φ = (1 + √5)/2. Cut the 62 balls from the big one, each its own cut.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let mut corners = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-phi, phi] {
            corners.extend([
                Point3::new(0.0, a, b),
                Point3::new(a, b, 0.0),
                Point3::new(b, 0.0, a),
            ]);
        }
    }
    let near = |p: Point3, q: Point3| (p.distance(q) - 2.0).abs() < 1e-9;
    let mut ways: Vec<Point3> = corners.clone();
    for i in 0..12 {
        for j in i + 1..12 {
            if !near(corners[i], corners[j]) {
                continue;
            }
            ways.push(corners[i] + corners[j]);
            for k in j + 1..12 {
                if near(corners[i], corners[k]) && near(corners[j], corners[k]) {
                    ways.push(corners[i] + corners[j] + corners[k]);
                }
            }
        }
    }
    let mut body = ball(s, [0.0; 3], 10.0, ID)?;
    for way in ways {
        let dimple = ball(s, (way.normalize() * 10.6).into(), 1.2, ID)?;
        body = apply(Op::Cut, &body, &dimple)?;
    }
    Ok(body)
}
