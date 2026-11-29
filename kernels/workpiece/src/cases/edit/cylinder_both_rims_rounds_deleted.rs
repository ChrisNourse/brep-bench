//! A cylinder of radius 6 on the z axis from z = 0 to z = 10, with both its rims rounded to radius
//! 2. The top round is a quarter of a torus whose tube has radius 2 about the circle of radius 4 at
//! z = 8, tangent to the top along the circle of radius 4 and to the side along the circle at z = 8;
//! the bottom round is its mirror image, about the circle of radius 4 at z = 2, tangent to the bottom
//! along the circle of radius 4 and to the side along the circle at z = 2.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 6.0, 0.0)?;
    let rims = pick(&post, |_, m, _| {
        near(radius(m), 6.0) && (near(m.z, 0.0) || near(m.z, 10.0))
    });
    let rounded = blended(&post, &rims, &round(2.0), true)?;
    let rounds = faces_at(&rounded, |p| {
        on_tube(p, 4.0, 8.0, 2.0) || on_tube(p, 4.0, 2.0, 2.0)
    });
    deleted(&rounded, &rounds)
}
