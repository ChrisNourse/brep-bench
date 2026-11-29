//! A ball of radius 5 about the origin standing in a conical seat. The seat is a plate, the
//! cylinder of radius 8 about the z axis from z = −6 to z = 5, with a cone hollowed out of its top:
//! everything above the cone z = 1 + r/2 (its apex at (0, 0, 1), opening upward, its side at about
//! 63.4° to the axis), so the seat slopes down and inward from the plate's top rim at radius 8, z =
//! 5. The ball is joined to it; the seat's cone meets the ball in the circle of radius 4 at z = 3,
//! a concave edge, the ball standing out of the seat above it.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The plate with everything above the cone z = 1 + ρ/2 taken
    // out, and the ball standing in it.
    let seat = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[0.0, -6.0], [8.0, -6.0], [8.0, 5.0], [0.0, 1.0]],
        None,
        None,
    ))?;
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let both = apply(Op::Union, &seat, &ball)?;
    let edge = pick(&both, |_, m, _| near(m.z, 3.0) && near(rho(m), 4.0));
    // 3 up the seat's cone, then at 15° to it, upward, to the ball.
    angled_off_ball(&both, &edge, (Point3::ZERO, 5.0), 3.0, 15.0)
}
