//! A hub: the tube about the z axis from z = 0 to z = 20, outer radius 10, its bore of radius 4, with
//! a keyway cut along the bore's whole length: the box −1 ≤ x ≤ 1, −5 ≤ y ≤ 0 cut away, so the
//! keyway is 2 wide and its floor is the plane y = −5. It has three faces, its floor and its two
//! walls (the planes x = −1 and x = 1), each running from one end of the hub to the other.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let hub = turned_z(
        s,
        &[[4.0, 0.0], [10.0, 0.0], [10.0, 20.0], [4.0, 20.0]],
        0.0,
    )?;
    let key = block(s, [-1.0, -5.0, -1.0], [1.0, 0.0, 21.0])?;
    let keyed = apply(Op::Cut, &hub, &key)?;
    let keyway = faces_at(&keyed, |p| {
        near(p.y, -5.0) || (near(p.x.abs(), 1.0) && p.y < 0.0)
    });
    deleted(&keyed, &keyway)
}
