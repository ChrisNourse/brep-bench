//! A curved block grooved by a bar drafted both ways from the plane its section is drawn in, as a
//! tool forged or cast from a parting line is, turned past the block.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // No sweep of a solid. What a solid turned about an axis passes
    // through is it where it starts and what its faces sweep where they
    // lead (where the turn moves them outward): on each flat face of the
    // bar that is where a linear function is at least nothing, a flat cut
    // of it, swept along the arc a point of it runs along. The bar, ten
    // flat faces, starts clear of the block.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (s20, c20) = 20.0_f64.to_radians().sin_cos();
    let t = 2.0_f64.to_radians().tan();
    let (u, v, n) = (
        Point3::X,
        Point3::new(0.0, c20, -s20),
        Point3::new(0.0, s20, c20),
    );
    // The rectangle at height h along n, its corners round in order.
    let ring = |h: f64| {
        let d = h.abs() * t;
        [
            (10.0 + d, -(2.0 - d)),
            (13.0 - d, -(2.0 - d)),
            (13.0 - d, 2.0 - d),
            (10.0 + d, 2.0 - d),
        ]
        .map(|(a, b)| u * a + v * b + n * h)
    };
    let (middle, waist) = (u * 11.5, ring(0.0));
    let mut faces = Vec::new();
    let mut face = |corners: Vec<Point3>| {
        let mut normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize();
        if normal.dot(corners[0] - middle) < 0.0 {
            normal = -normal;
        }
        faces.push((corners, normal));
    };
    for h in [-4.0, 4.0] {
        let end = ring(h);
        face(end.to_vec());
        for k in 0..4 {
            let j = (k + 1) % 4;
            face(vec![waist[k], waist[j], end[j], end[k]]);
        }
    }
    let swept = screw_led(&faces, 0.0, -140.0, 140.0)?;
    apply(Op::Cut, &sector, &swept)
}
