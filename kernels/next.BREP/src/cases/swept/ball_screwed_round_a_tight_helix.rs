//! The solid a ball of radius 2 fills as its centre runs two turns of the helix of radius 1.5 about
//! the z axis rising 3 a turn: everything within 2 of the helix's arc.
//!
//! Through the kernel's whole sweep of a solid (`sweep_solid`): the ball, a solid of revolution
//! about the vertical line through its centre (1.5, 0, 0), its meridian the half disc of radius 2;
//! screwed about the z axis through two turns. The helix turns tighter than the ball (radius of
//! curvature (1.5² + p²)/1.5 ≈ 1.652, p = 3/2π) and its turns overlap, so the tube about it folds
//! and meets itself: the kernel bounds the sweep by the tube where no point of the arc is nearer
//! than 2 (cut across the fold and along the helix where the next turn's tube takes over) and by
//! the two end balls beyond it.
use crate::solids::p;
use crate::solids::swept::{revolved_tool, turn_about_z, Piece};
use crate::Refusal;
use brep_kernel::{sweep_solid, BrepSolid};
use std::f64::consts::{PI, TAU};

const RADIUS: f64 = 1.5;
const BALL: f64 = 2.0;

pub fn build() -> Result<BrepSolid, Refusal> {
    let ball = revolved_tool(p(RADIUS, 0.0, -BALL), p(0.0, 0.0, 1.0), p(1.0, 0.0, 0.0), &[
        Piece::Arc { centre: [0.0, BALL], radius: BALL, start: -PI / 2.0, end: PI / 2.0 },
        Piece::Line { from: [0.0, 2.0 * BALL], to: [0.0, 0.0] },
    ]);
    Ok(sweep_solid(&ball, &turn_about_z(0.0, 2.0 * TAU, 3.0 / TAU))?)
}
