//! In the xz plane, take the rectangle with x from 6 to 10 and z from 0 to 4. Revolve it a full
//! turn about the z axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let washer = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[6.0, 0.0], [10.0, 0.0], [10.0, 4.0], [6.0, 4.0]],
        None,
        None,
    ))?;
    Ok(washer)
}
