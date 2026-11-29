//! A ball of radius 10 centered on the origin, less a ball of radius 0.8 whose center is 10.4 from
//! the origin, at height z = 5.501, on the half-plane that leaves the z axis at 120° from +x toward
//! +y: the center (ρ cos 120°, ρ sin 120°, 5.501), ρ = √(10.4² − 5.501²) ≈ 8.826. One dimple, as on
//! a golf ball.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // Both balls' poles on the vertical through their centers.
    let (h, a) = (5.501_f64, 120.0_f64.to_radians());
    let rho = (10.4_f64 * 10.4 - h * h).sqrt();
    let big = ball(s, [0.0; 3], 10.0, ID)?;
    let small = ball(s, [rho * libm::cos(a), rho * libm::sin(a), h], 0.8, ID)?;
    apply(Op::Cut, &big, &small)
}
