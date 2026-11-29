//! A sheet of revolution about the z axis, a pan with a tight bend: a flat floor, the disk of
//! radius 5 in the plane z = 0; a bend, the quarter of a torus whose tube has radius 1 about the
//! circle of radius 5 at z = 1, from the floor's edge out and up to the circle of radius 6 at z =
//! 1; and a wall, the cylinder of radius 6 from z = 1 up to z = 8. Its faces meet tangentially. In
//! the half-plane through the axis, with (ρ, z) the distance from the axis and the height, it is
//! the line from (0, 0) to (5, 0), the quarter circle of radius 1 about (5, 1) to (6, 1), and the
//! line up to (6, 8), turned a whole turn.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The cylinder with its bottom rim rounded: its faces but the top are the sheet.
    let (solid, sheet) = cup(s, 6.0, 1.0, 8.0)?;
    done(thicken(&solid, &sheet, -3.0, false, false))
}
