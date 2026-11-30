//! A flat solid cone on the z axis: its base the disk of radius 6.5 at z = 0, its apex at (0, 0,
//! 3.5). Its side meets its base at only about 28.3°. The rim where they meet, the circle of radius
//! 6.5 at z = 0, is rounded to radius 0.15: the round is a piece of a torus whose tube has radius
//! 0.15 about the circle of radius 6.5 − 0.15(6.5 + √54.5)/3.5 ≈ 5.905 at z = 0.15, tangent to the
//! base and to the side.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = turned_z(s, &[[0.0, 0.0], [6.5, 0.0], [0.0, 3.5]], 0.0)?;
    let rim = pick(&cone, |_, m, _| near(m.z, 0.0) && near(radius(m), 6.5));
    let rounded = blended(&cone, &rim, &round(0.15), true)?;
    let kept = faces_at(&rounded, |p| {
        on_cone(p, (6.5, 0.0), (0.0, 3.5)) || near(p.z, 0.0)
    });
    deleted(&rounded, &others(&rounded, &kept))
}
