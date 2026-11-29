//! A sheet: five faces of the cube from the origin to (10, 10, 10), its floor at z = 0 and its four
//! walls, with no top: an open tray, its boundary the square of the walls' top edges at z = 10.
//! Thicken it by 1 out of the cube, with its edges kept sharp: each face moves 1 along its normal,
//! and the moved faces, which part at the tray's edges, are extended until they meet, so that no
//! round is added.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let solid = block(s, [0.0; 3], [10.0; 3])?;
    let top = faces_at(&solid, |p| near(p.z, 10.0));
    let faces: Vec<usize> = (0..solid.faces.len())
        .filter(|f| !top.contains(f))
        .collect();
    let d = 1.0;
    done(thicken(&solid, &faces, d, false, true))
}
