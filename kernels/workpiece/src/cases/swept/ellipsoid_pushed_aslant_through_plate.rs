//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by an
//! ellipsoid pushed aslant wholly through it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::arcs::ellipse;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The ellipsoid is the ball of radius 1 stretched
    // by L = diag(3, 2, 1.5) and moved to its center; slid along v, it
    // passes through L of what the ball does slid along w = L⁻¹v, the
    // capsule whose middle is the disc square to w slid along w. So every
    // line along the push that meets the ellipsoid meets L of that disc,
    // the ellipse whose conjugate half-diameters are L of two square
    // directions square to w, and what the ellipsoid passes through is it
    // where it starts and where it stops (both clear of the plate) and
    // that ellipse's disc slid along v.
    let plate = block(s, [-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?;
    let stretch = Point3::new(3.0, 2.0, 1.5);
    let v = Point3::new(4.0, 3.0, 12.0);
    let w = (v / stretch).normalize();
    let (a, b) = w.any_orthonormal_pair();
    let centre = Point3::new(-2.0, -1.5, -4.0);
    let rim = ellipse(centre, a * stretch, b * stretch, std::f64::consts::TAU);
    let hole = slid("hole", &[rim], v)?;
    apply(Op::Cut, &plate, &hole)
}
