//! A cube of side 10 between the origin and (10, 10, 10). Round the edge where its faces x = 10 and
//! y = 10 meet, to radius 2.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    let edges = pick(&cube, |_, m, _| near(m.x, 10.0) && near(m.y, 10.0));
    blended(&cube, &edges, &round(2.0), true)
}
