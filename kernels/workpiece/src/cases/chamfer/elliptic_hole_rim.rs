//! The plate of `fillet/elliptic-hole-rim`: from (−15, −10, 0) to (15, 10, 4), with a hole right
//! through it on the ellipse x²/6² + y²/3² = 1 (semi-axes 6 along x and 3 along y). Chamfer the
//! hole's rim on the top face, the ellipse where the hole's wall meets the top at z = 4, by 1 on
//! both faces: 1 out from the rim across the top, square to it, and 1 down the wall. The rim on the
//! bottom face stays sharp.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-15.0, -10.0, 0.0], [15.0, 10.0, 4.0])?;
    let bore = stretched(
        &rod(s, 2, [0.0, 0.0], -1.0, 5.0, 1.0, 0.0)?,
        [6.0, 3.0, 1.0],
    )?;
    let holed = apply(Op::Cut, &plate, &bore)?;
    let on = |p: Point3| near(p.z, 4.0) && near((p.x / 6.0).powi(2) + (p.y / 3.0).powi(2), 1.0);
    let rim = pick(&holed, |a, m, b| on(a) && on(m) && on(b));
    blended(&holed, &rim, &flat(1.0, 1.0), true)
}
