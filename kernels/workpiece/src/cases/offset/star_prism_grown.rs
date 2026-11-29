//! A five-pointed star prism: its outline in the xy plane is the polygon through ten points around
//! the origin, alternately 10 and 5 from it, the first at 10 on the +y axis, (0, 10), and each next
//! 36° further anticlockwise, so that the points of the star are 10 from the origin at 90°, 162°,
//! 234°, 306° and 18°, and its inside corners 5 from it at 126°, 198°, 270°, 342° and 54°. It is
//! extruded 2 along +z. Grow it by 1/2: the solid of every point within 1/2 of the prism.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // Ten corners, alternately 10 and 5 from the origin, the first on the +y axis.
    let corners: Vec<[f64; 2]> = (0..10)
        .map(|k| {
            let r = if k % 2 == 0 { 10.0 } else { 5.0 };
            let at = (90.0 + 36.0 * f64::from(k)).to_radians();
            [r * libm::cos(at), r * libm::sin(at)]
        })
        .collect();
    grown(&prism(&corners, 0.0, 2.0)?, 0.5)
}
