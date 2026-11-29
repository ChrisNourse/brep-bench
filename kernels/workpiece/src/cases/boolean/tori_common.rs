//! Two solid tori about the z axis, each with a middle circle of radius 5 and a tube of radius 2.
//! The first middle circle lies in z = −1, the second in z = 1. Make their common part.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let at = |s: &mut Scene, z: f64| made(torus(s, 5.0, 2.0, 0.0)?.moved(&|p| p + Point3::Z * z));
    let lower = at(s, -1.0)?;
    let upper = at(s, 1.0)?;
    apply(Op::Intersect, &lower, &upper)
}
