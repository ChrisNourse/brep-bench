//! A round blank machined into a dome by a five-axis program of four cutters: roughed by a bull-
//! nose mill in level rings, finished by a ball-end mill held square to the dome along 180
//! meridians and round 15 circles near its pole, then spot-faced and drilled at twelve points, each
//! square to the dome. The last and hardest of the machining cases (`cnc/`): 238 passes and over a
//! thousand moves, most of them with the cutter leaning, the finishing passes crowding together
//! toward the pole until neighbours lie a third of a millimetre apart. It has no closed form.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "the kernel has no sweep of a solid along a rigid motion: the leaning ball-end mill turned \
         about the trunnion's level axes, and the bull-nose mill turned about z, sweep envelopes \
         it cannot make, over a thousand moves"
            .into(),
    ))
}
