//! A cube from the origin to (30, 30, 30), drilled right through by fifteen holes of radius 2.5,
//! all of them cut from it:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let mut cube = block(s, [0.0; 3], [30.0; 3])?;
    let at = [7.5, 15.0, 22.5];
    let mut holes = Vec::new();
    for a in at {
        holes.push(rod(s, 0, [a, 15.0], -1.0, 31.0, 2.5, 0.0)?);
        holes.push(rod(s, 1, [a, 15.0], -1.0, 31.0, 2.5, 0.0)?);
        for b in at {
            holes.push(rod(s, 2, [a, b], -1.0, 31.0, 2.5, 0.0)?);
        }
    }
    for hole in &holes {
        cube = apply(Op::Cut, &cube, hole)?;
    }
    Ok(cube)
}
