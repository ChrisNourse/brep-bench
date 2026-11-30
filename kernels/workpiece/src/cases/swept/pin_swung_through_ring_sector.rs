//! A curved block with a slot swung through it by a pin.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let pin = rod(s, 0, [0.0, 0.0], 6.0, 11.0, 0.5, 0.0)?;
    let slot = swung(&pin, -140.0, 140.0, "slot")?;
    apply(Op::Cut, &sector, &slot)
}
