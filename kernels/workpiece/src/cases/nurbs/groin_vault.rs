//! The common part of two blocks with barrel-vaulted tops, the second the first turned a quarter
//! turn about the z axis, so that the two vaults cross at right angles: a groin vault.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let first = barrel_vault()?;
    let second = handmade(first.moved(&|p| Point3::new(-p.y, p.x, p.z)))?;
    apply(Op::Intersect, &first, &second)
}
