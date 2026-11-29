//! A cube, the box from the origin to (10, 10, 10), with the three edges that meet at its corner (10,
//! 10, 10) rounded to radius 2. Each round is a quarter cylinder about a line 2 inside its edge, and
//! where the three meet the corner is an eighth of a ball of radius 2 about (8, 8, 8): four faces,
//! tangent to each other and to the cube's faces.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    let corner = Point3::splat(10.0);
    let edges = pick(&cube, |a, _, b| {
        a.distance(corner) < 1e-6 || b.distance(corner) < 1e-6
    });
    let rounded = blended(&cube, &edges, &round(2.0), true)?;
    // The rounds lie within 2 of at least two of the corner's faces.
    let rounds = faces_at(&rounded, |p| {
        p.to_array().iter().filter(|c| **c > 8.0 - 1e-6).count() >= 2
    });
    deleted(&rounded, &rounds)
}
