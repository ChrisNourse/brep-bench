//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a ring pushed
//! straight down into it at a lean, stopping wholly inside it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::arcs::ellipse;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The ring is everything within 1 of the circle
    // C through its tube's centers, so what it passes through slid along
    // v is everything within 1 of what C passes through: the sheet C
    // slid along v (a slanted cylinder's side), thickened by 1 either way
    // with the kernel's thicken, and, about the sheet's two rims (C where
    // it starts and where it stops), the ring where it starts and where
    // it stops. Seen along v, C is an ellipse that turns no tighter than
    // (3 cos 35°)²/3 ≈ 2.01, wider than the tube, so the sheet's slabs do
    // not fold.
    let block = block(s, [-8.0; 3], [8.0, 8.0, 0.0])?;
    let (sin, cos) = 35.0_f64.to_radians().sin_cos();
    let axis = Point3::new(sin, 0.0, cos);
    let centre = Point3::new(0.0, 0.0, 4.0);
    let by = Point3::new(0.0, 0.0, -8.0);
    let side = axis.cross(Point3::Y);
    let c = ellipse(centre, side * 3.0, Point3::Y * 3.0, std::f64::consts::TAU);
    let swept_c = slid("circle", &[c], by)?;
    let flat =
        |p: Point3| (p - centre).dot(axis).abs() < 1e-7 || (p - centre - by).dot(axis).abs() < 1e-7;
    let sheet: Vec<usize> = (0..swept_c.faces.len())
        .filter(|f| !faces_at(&swept_c, flat).contains(f))
        .collect();
    let mut all = kernel(thicken(&swept_c, &sheet, 1.0, true, false))?;
    let ring = setup(s.turned(
        centre.to_array(),
        DQuat::from_rotation_arc(Point3::Y, axis),
        &[],
        Some(([3.0, 0.0], 1.0)),
        None,
    ))?;
    all = apply(Op::Union, &all, &placed(&ring, &|p| p + by)?)?;
    apply(Op::Cut, &block, &all)
}
