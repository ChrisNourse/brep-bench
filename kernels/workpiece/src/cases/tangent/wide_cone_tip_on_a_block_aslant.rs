//! A block from (−10, −10, −4) to (10, 10, 0), united with a solid cone standing on its apex on the
//! middle of the block's top face. The cone's apex is at the origin and its base is a disk of
//! radius 3, 3 from the apex along its axis, which runs from the origin along (1, 0.3, 3): it leans
//! about 19.2° from +z, toward a bearing about 16.7° above +x.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let base = block(s, [-10.0, -10.0, -4.0], [10.0, 10.0, 0.0])?;
    let tip = cone_along(s, [0.0; 3], [1.0, 0.3, 3.0], 3.0, 3.0)?;
    apply(Op::Union, &base, &tip)
}
