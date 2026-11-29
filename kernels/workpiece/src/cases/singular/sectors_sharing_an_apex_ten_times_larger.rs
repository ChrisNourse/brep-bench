//! The two sectors of `singular/sectors-sharing-an-apex`, ten times larger. A spherical sector is
//! the solid a cone of half-angle 45° with its apex at the center of a ball of radius 100 cuts from
//! the ball: the part of the ball within 45° of the cone's axis, bounded by the cone's side and a
//! cap of the sphere. Make two, both with their apex at the origin: the first about the z axis,
//! toward +z, and the second the first turned 60° about the y axis, so that its axis runs along
//! (sin 60°, 0, cos 60°). Make the solid common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // A cone from the origin up, wide and tall enough to reach
    // out of the ball; and the same, leant 60° about y.
    let ball = ball(s, [0.0; 3], 100.0, rotation_x(0.7))?;
    let up = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[0.0, 0.0], [120.0, 120.0], [0.0, 120.0]],
        None,
        None,
    ))?;
    let lean = rotation_y(60.0_f64.to_radians());
    let leant = made(up.moved(&|p| lean * p))?;
    let first = apply(Op::Intersect, &ball, &up)?;
    apply(Op::Intersect, &first, &leant)
}
