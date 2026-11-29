//! A plate 12 thick, from z = 0 to z = 12, whose outline is six round lobes and six hollows between
//! them, every one running on tangent into the next, with both its rims rounded to radius 1.
use crate::blends::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    let way = |degrees: f64| from_angle(degrees.to_radians()).rotate(Point2::X);
    let far = 20.0 * 3f64.sqrt() + 6.0 * 29f64.sqrt();
    let lobe = |k: usize| way(60.0 * k as f64) * 40.0;
    let hollow = |k: usize| way(60.0 * k as f64 + 30.0) * far;
    // Where lobe k touches the hollow h, from the lobe's centre.
    let touch = |k: usize, h: usize| (hollow(h) - lobe(k)).normalize();
    let mut outline = hand::Sided::default();
    for k in 0..6 {
        let next = (k + 1) % 6;
        outline.arc(lobe(k), 8.0, touch(k, (k + 5) % 6), touch(k, k));
        outline.arc(hollow(k), 30.0, -touch(k, k), -touch(next, k));
    }
    let plate = prism(outline, 0.0, 12.0, 200.0)?;
    let mut rims = level(&plate, 0.0);
    rims.extend(level(&plate, 12.0));
    blended(&plate, &rims, &round(1.0), true)
}
