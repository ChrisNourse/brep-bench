//! A sheet: five faces of the cube from the origin to (10, 10, 10), its floor at z = 0 and its four
//! walls, with no top: an open tray, its boundary the square of the walls' top edges at z = 10.
//! Thicken it by 1 out of the cube, with its edges rounded: each face moves 1 along its normal, the
//! gap the moved faces leave at each of the tray's eight edges (the floor's four and the four
//! upright ones between walls) is closed by the quarter of the cylinder of radius 1 about the edge
//! that lies between them, and the gap left at each of the floor's four corners by the eighth of
//! the ball of radius 1 about the corner that lies between those.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let solid = block(s, [0.0; 3], [10.0; 3])?;
    let top = faces_at(&solid, |p| near(p.z, 10.0));
    let faces: Vec<usize> = (0..solid.faces.len())
        .filter(|f| !top.contains(f))
        .collect();
    let d = 1.0;
    done(thicken(&solid, &faces, d, false, false))
}
