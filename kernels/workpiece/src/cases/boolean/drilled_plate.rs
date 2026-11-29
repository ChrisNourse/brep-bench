//! A plate from the origin to (100, 20, 10). Drill nine holes of radius 2 through it along z, at y
//! = 10 and x = 10, 20, 30, … 90. Drill them one after another, each hole its own cut.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let mut plate = block(s, [0.0; 3], [100.0, 20.0, 10.0])?;
    for k in 1..=9 {
        let drill = rod(s, 2, [10.0 * f64::from(k), 10.0], -1.0, 11.0, 2.0, 0.0)?;
        plate = apply(Op::Cut, &plate, &drill)?;
    }
    Ok(plate)
}
