//! A sheet of revolution about the z axis, a cup: a flat floor, the disk of radius 4 in the plane z
//! = 0; a bend, the quarter of a torus whose tube has radius 2 about the circle of radius 4 at z =
//! 2, from the floor's edge out and up to the circle of radius 6 at z = 2; and a wall, the cylinder
//! of radius 6 from z = 2 up to z = 10. Its faces meet tangentially. In the half-plane through the
//! axis, with (ρ, z) the distance from the axis and the height, it is the line from (0, 0) to (4,
//! 0), the quarter circle of radius 2 about (4, 2) to (6, 2), and the line up to (6, 10), turned a
//! whole turn.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The cylinder with its bottom rim rounded: its faces but the top are the sheet.
    let (solid, sheet) = cup(s, 6.0, 2.0, 10.0)?;
    done(thicken(&solid, &sheet, -3.0, false, false))
}
