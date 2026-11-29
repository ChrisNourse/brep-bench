//! A closed hollow dome with a post inside it.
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
    let plate = rod(s, 2, [0.0, 0.0], -2.0, 0.0, 20.0, 0.0)?;
    let outer = ball(s, [0.0; 3], 20.0, ID)?;
    let inner = ball(s, [0.0; 3], 18.0, ID)?;
    let below = block(s, [-25.0, -25.0, -25.0], [25.0, 25.0, 0.0])?;
    let shell = apply(Op::Cut, &apply(Op::Cut, &outer, &inner)?, &below)?;
    let dome = apply(Op::Union, &plate, &shell)?;
    let post = rod(s, 2, [0.0, 0.0], -1.0, 25.0, 3.0, 0.3)?;
    let rest = apply(Op::Cut, &post, &dome)?;
    let inside = lump_at(&rest, &|p| near(p.z, 0.0))?;
    apply(Op::Union, &dome, &inside)
}
