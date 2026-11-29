//! A block with a barrel-vaulted top, from which everything above the plane z = 16 is cut away.
//! That plane touches the vault along its crown, so the cut removes nothing and the solid is the
//! whole block; the cut is the case.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let above = block(s, [-far, -far, 16.0], [far, far, far])?;
    apply(Op::Cut, &barrel_vault()?, &above)
}
