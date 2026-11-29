//! A curved block with a notch cut into it by a ball on a leaning stem, swung partway into it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the stem leans to the turn's axis, so under the turn it touches what it sweeps along curves that are none of its own lines or circles (the leaning cylinder's contact moves round it with the height); what it sweeps is bounded by the surfaces of revolution of those curves, an envelope the implementation would have to compute"
            .into(),
    ))
}
