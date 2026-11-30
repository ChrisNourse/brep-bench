//! Two blocks, united. The first runs from the origin to (10, 6, 4). The second is a copy of it
//! with each face moved by a hair, some out and some in, from 10⁻⁸ to 10⁻⁵: it runs from (−10⁻⁷,
//! 2·10⁻⁷, −10⁻⁵) to (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0, 6.0, 4.0])?;
    let b = block(s, [-1e-7, 2e-7, -1e-5], [10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8])?;
    apply(Op::Union, &a, &b)
}
