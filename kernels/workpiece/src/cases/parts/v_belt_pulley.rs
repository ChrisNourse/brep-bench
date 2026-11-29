//! A pulley turned about the z axis, symmetric about the plane z = 0:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let hub = rod(s, 2, [0.0, 0.0], -14.0, 14.0, 12.0, 0.0)?;
    let rim = rod(s, 2, [0.0, 0.0], -9.0, 9.0, 28.0, 0.0)?;
    let bore = rod(s, 2, [0.0, 0.0], -15.0, 15.0, 6.0, 0.0)?;
    let groove = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[22.0, 0.0], [29.0, -5.0], [29.0, 5.0]],
        None,
        None,
    ))?;
    let pulley = apply(Op::Cut, &apply(Op::Union, &hub, &rim)?, &bore)?;
    apply(Op::Cut, &pulley, &groove)
}
