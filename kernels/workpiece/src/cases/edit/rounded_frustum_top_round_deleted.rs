//! A cone frustum on the z axis, from the disk of radius 6 at z = 0 to the disk of radius 3 at z = 6
//! (its side the cone 2r + z = 12), with both its rims rounded to radius 3/2: each round a piece of a
//! torus of tube radius 3/2 tangent to the end and to the cone.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 6.0), 0.0)?;
    let rims = pick(&cone, |_, m, _| {
        near(m.z, 0.0) && near(radius(m), 6.0) || near(m.z, 6.0) && near(radius(m), 3.0)
    });
    let rounded = blended(&cone, &rims, &round(1.5), true)?;
    let kept = faces_at(&rounded, |p| {
        on_cone(p, (6.0, 0.0), (3.0, 6.0)) || near(p.z, 0.0) || near(p.z, 6.0)
    });
    // The top round: what is neither the cone nor an end, above the middle.
    let above = faces_at(&rounded, |p| p.z > 3.0);
    let rounds: Vec<usize> = others(&rounded, &kept)
        .into_iter()
        .filter(|f| above.contains(f))
        .collect();
    deleted(&rounded, &rounds)
}
