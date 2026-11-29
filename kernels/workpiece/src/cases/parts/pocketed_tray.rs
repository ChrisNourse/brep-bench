//! An open tray lying on its back, its opening facing −y. It is made in three steps.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = block(s, [-36.0, 0.0, -24.0], [36.0, 16.0, 24.0])?;
    let pocket = block(s, [-33.0, -1.0, -21.0], [33.0, 13.0, 21.0])?;
    let mut tray = apply(Op::Cut, &whole, &pocket)?;
    for (x, z) in [(26.0, 14.0), (-26.0, 14.0), (-26.0, -14.0), (26.0, -14.0)] {
        let post = rod(s, 1, [x, z], 5.0, 13.0, 5.0, 0.0)?;
        let hole = rod(s, 1, [x, z], 4.0, 14.0, 2.0, 0.0)?;
        let standoff = apply(Op::Cut, &post, &hole)?;
        tray = apply(Op::Union, &tray, &standoff)?;
    }
    Ok(tray)
}
