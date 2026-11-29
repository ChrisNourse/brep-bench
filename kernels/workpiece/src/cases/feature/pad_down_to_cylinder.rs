//! A cylinder of radius 10 lying along the x axis, from x = −20 to x = 20, with a square pad on
//! top. The pad is the square |x| ≤ 3, |y| ≤ 3 in the plane z = 15, extruded down (along −z) until
//! it meets the cylinder's side, and joined to the cylinder.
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
    let drum = rod(s, 0, [0.0, 0.0], -20.0, 20.0, 10.0, 0.0)?;
    let pad = block(s, [-3.0, -3.0, -15.0], [3.0, 3.0, 15.0])?;
    let rest = apply(Op::Cut, &pad, &drum)?;
    let above = lump_at(&rest, &|p| near(p.z, 15.0))?;
    apply(Op::Union, &drum, &above)
}
