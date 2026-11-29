//! A C-shaped bracket with a hole drilled through its upper arm and no further.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let lumps = |solid: &Solid| solid.lumps().map_err(|why| Grade::Refused(why.to_string()));
    // The lump of `solid` with a corner where `there` says.
    let lump_at = |solid: &Solid, there: &dyn Fn(Point3) -> bool| -> Built {
        lumps(solid)?
            .into_iter()
            .find(|lump| lump.vertices.iter().any(|v| there(v.point)))
            .ok_or_else(|| Grade::Refused("nothing lies ahead to stop at".into()))
    };
    let lower = block(s, [0.0, -10.0, 0.0], [40.0, 10.0, 6.0])?;
    let back = block(s, [0.0, -10.0, 6.0], [6.0, 10.0, 24.0])?;
    let upper = block(s, [0.0, -10.0, 24.0], [40.0, 10.0, 30.0])?;
    let bracket = apply(Op::Union, &apply(Op::Union, &lower, &back)?, &upper)?;
    // The drill, and of what it meets, what it meets first.
    let drill = rod(s, 2, [28.0, 0.0], -1.0, 31.0, 4.0, 0.0)?;
    let met = apply(Op::Intersect, &drill, &bracket)?;
    let first = lump_at(&met, &|p| near(p.z, 30.0))?;
    apply(Op::Cut, &bracket, &first)
}
