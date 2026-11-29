//! A prism 6 high, from z = 0 to z = 6, on the pentagon (0, 0), (8, 0), (8, 5), (4, 5 + 4 tan
//! 0.5°), (0, 5): a block 8 by 5 whose top is two faces each tilted 0.5° up to a ridge along x = 4,
//! so they meet at 179°, nearly flat. Round the ridge with a fillet of radius 180.
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let top = 5.0 + 4.0 * 0.5f64.to_radians().tan();
    let roof = polygon(&[[0.0, 0.0], [8.0, 0.0], [8.0, 5.0], [4.0, top], [0.0, 5.0]]);
    let prism = prism(roof, 0.0, 6.0, 30.0)?;
    let ridge = pick(&prism, |_, m, _| near(m.x, 4.0) && near(m.y, top));
    blended(&prism, &ridge, &round(180.0), true)
}
