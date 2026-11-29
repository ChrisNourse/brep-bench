//! The solid a regular tetrahedron fills as it is carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    // The cube from (3, −1, −1) to (5, 1, 1) with a corner cut off at each of the four corners
    // the tetrahedron leaves out: past the plane through the three corners beside it.
    let corners = [
        Point3::new(5.0, 1.0, 1.0),
        Point3::new(5.0, -1.0, -1.0),
        Point3::new(3.0, 1.0, -1.0),
        Point3::new(3.0, -1.0, 1.0),
    ];
    let middle = Point3::new(4.0, 0.0, 0.0);
    let mut tool = block(s, [3.0, -1.0, -1.0], [5.0, 1.0, 1.0])?;
    for skip in 0..4 {
        let face: Vec<Point3> = (0..4).filter(|&k| k != skip).map(|k| corners[k]).collect();
        let mut n = (face[1] - face[0]).cross(face[2] - face[0]).normalize();
        if n.dot(face[0] - middle) < 0.0 {
            n = -n;
        }
        let beyond = setup(s.cube(
            (face[0] + n * 5.0).to_array(),
            [10.0, 10.0, 10.0],
            DQuat::from_rotation_arc(Point3::Z, n),
        ))?;
        tool = apply(Op::Cut, &tool, &beyond)?;
    }
    // Right-handed about the z axis, rising 5 a turn, from a turn of 0° to one of 540°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: 0.0,
        to: 540f64.to_radians(),
        rise: 5.0 / std::f64::consts::TAU,
    };
    kernel(passed(&tool, &screw, "screwed"))
}
