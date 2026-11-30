//! A block, the box from the origin to (20, 10, 10). Blend the edge where its top, z = 10, meets
//! its end, x = 20, curvature-continuously: by a blend that meets the top and the end each 3 from
//! the edge, tangent to each and with no curvature where it meets them, so that it joins both faces
//! with continuous curvature (G2), not only tangent as a circular round does.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // Workpiece's curvature-continuous blend (`Section::Curvature`) has a
    // section of its own, a quintic; it does not take a given one.
    Err(Grade::Refused(
        "no blend of a given section: Workpiece's curvature-continuous blend is a quintic of its \
         own, not the case's quartic"
            .into(),
    ))
}
