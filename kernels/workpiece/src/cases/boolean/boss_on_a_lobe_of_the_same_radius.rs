//! A dog-bone plate with a round boss standing on one of its lobes, the boss exactly as wide as the
//! lobe and on the same axis.
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    // The outline, round from the bottom side: each blend's centre 6
    // off its side and 16 from its lobe's, and each lobe's outer arc
    // in quarters at most.
    let c = 30.0 - 2.0 * 39.0_f64.sqrt();
    let p = |x: f64, y: f64| Point2::new(x, y);
    let to_lobe = p(30.0 - c, 10.0) / 16.0;
    let mut outline = hand::Sided::default();
    for side in [1.0, -1.0] {
        // The waist's side, then on into the lobe toward x = 30·side.
        let (lobe, blend) = (p(30.0 * side, 0.0), p(c * side, -10.0 * side));
        let from_blend = p(to_lobe.x * side, to_lobe.y * side);
        outline.line(p(-c * side, -4.0 * side), p(c * side, -4.0 * side));
        outline.arc(blend, 6.0, p(0.0, side), from_blend);
        let mut way = -from_blend;
        for next in [p(0.0, -side), p(side, 0.0), p(0.0, side)] {
            outline.arc(lobe, 10.0, way, next);
            way = next;
        }
        let back = p(-from_blend.x, from_blend.y);
        outline.arc(lobe, 10.0, way, back);
        outline.arc(p(c * side, 10.0 * side), 6.0, -back, p(0.0, -side));
    }
    let plate = carried(
        &outline.sides,
        &|_| outline.points.clone(),
        Point3::ZERO,
        Point3::new(0.0, 0.0, 10.0),
        Point3::Y,
        100.0,
    )?;
    let boss = rod(s, 2, [30.0, 0.0], 0.0, 30.0, 10.0, 0.0)?;
    apply(Op::Union, &plate, &boss)
}
