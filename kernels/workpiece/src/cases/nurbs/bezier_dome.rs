//! A block standing on the square 0 ≤ x ≤ 20, 0 ≤ y ≤ 20 of the xy plane, its floor flat at z = 0,
//! its four sides upright in the planes x = 0, x = 20, y = 0 and y = 20, and its top a bicubic
//! Bézier patch.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    bezier_dome()
}
