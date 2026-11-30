//! The rod and groove of `swept/torus-screwed-through-rod` turned rigidly about the origin so that
//! the rod's axis is w = (1, 2, 2)/3: the cylinder of radius 5 about the line through the origin
//! along w, from the origin to 20w, with a helical groove ground by a wheel carried along a screw.
//! The wheel: a torus, radii 6 and 2, centred at 11.5u, its axis cos h·v − sin h·w with
//! h = atan(2π·5.5 / 30). The screw: about the rod's axis, right-handed about w, rising 30 along w a
//! turn, from a turn of −108° to +348°; u = (2, −2, 1)/3 and v = (2, 1, −2)/3. Everything the
//! wheel passes through, cut.
//!
//! kentron's cut by a motion (`sweep::cut_by_motion`), as in `swept/torus-screwed-through-rod`,
//! with the rod, the wheel and the screw in the tilted frame.
use crate::shared::swept::{tilted, tilted_direction};
use kentron::math::{Axis, Frame, Point2};
use kentron::sweep::{self, Blank, MeridianPiece, Motion, MotionStep, Tool};
use kentron::topology::{Model, Shape};
use std::f64::consts::TAU;

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let (u, w) = (tilted_direction(1.0, 0.0, 0.0), tilted_direction(0.0, 0.0, 1.0));
    let rod = Blank::Disc { frame: Frame::new(tilted(0.0, 0.0, 0.0), w, u), radius: 5.0, height: 20.0 };
    let h = (TAU * 5.5 / 30.0).atan();
    let frame = Frame::new(tilted(11.5, 0.0, 0.0), tilted_direction(0.0, h.cos(), -h.sin()), u);
    let wheel = Tool::Revolved { frame, meridian: vec![MeridianPiece::Arc { centre: Point2::new(6.0, 0.0), radius: 2.0, start: 0.0, end: TAU }] };
    // The screw, t its turn in radians: rising 30 a turn.
    let screw = MotionStep { axis: Axis::new(tilted(0.0, 0.0, 0.0), w), turn: 1.0, advance: 30.0 / TAU };
    let motion = Motion { steps: vec![screw], from: (-108f64).to_radians(), to: 348f64.to_radians() };
    sweep::cut_by_motion(m, &rod, &wheel, &motion)
}
