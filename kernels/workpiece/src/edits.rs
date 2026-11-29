//! Helpers of the edit and shell cases: faces deleted and healed, turned outlines, and the places
//! faces are picked by.
use crate::prelude::*;

/// `solid` with its faces `faces` deleted, the faces around them run on
/// until they close the gap: Workpiece's Delete of faces of a solid.
pub fn deleted(solid: &Solid, faces: &[usize]) -> Built {
    if faces.is_empty() {
        return Err(Grade::Crashed("setup: no face to delete was found".into()));
    }
    done(workpiece_shape::heal::faces_deleted(solid, faces))
}

/// The faces of `solid` other than `kept`.
pub fn others(solid: &Solid, kept: &[usize]) -> Vec<usize> {
    (0..solid.faces.len())
        .filter(|f| !kept.contains(f))
        .collect()
}

/// What the outline through `corners` (distance from the z axis,
/// height) sweeps turning about the z axis, its seam turned by `seam`.
pub fn turned_z(s: &mut Scene, corners: &[[f64; 2]], seam: f64) -> Built {
    turned_about(s, [0.0; 2], corners, seam)
}

/// As [`turned_z`], about the upright line through `at`.
pub fn turned_about(s: &mut Scene, at: [f64; 2], corners: &[[f64; 2]], seam: f64) -> Built {
    setup(s.turned(
        [at[0], at[1], 0.0],
        rotation_z(seam) * upright(),
        corners,
        None,
        None,
    ))
}

/// The cone frustum about the z axis from radius `r0` at height `z0` to
/// radius `r1` at height `z1`, its seam turned by `seam`.
pub fn frustum(s: &mut Scene, (r0, z0): (f64, f64), (r1, z1): (f64, f64), seam: f64) -> Built {
    turned_z(s, &[[0.0, z0], [r0, z0], [r1, z1], [0.0, z1]], seam)
}

/// The distance of `p` from the z axis.
pub fn radius(p: Point3) -> f64 {
    libm::hypot(p.x, p.y)
}

/// Whether `p` is on the torus about the z axis whose tube of `tube`
/// runs round the circle of radius `middle` at height `z`.
pub fn on_tube(p: Point3, middle: f64, z: f64, tube: f64) -> bool {
    near(libm::hypot(radius(p) - middle, p.z - z), tube)
}

/// Whether `p` is on the cone about the z axis of radius `r0` at height
/// `z0` and `r1` at `z1`.
pub fn on_cone(p: Point3, (r0, z0): (f64, f64), (r1, z1): (f64, f64)) -> bool {
    near(radius(p), r0 + (r1 - r0) * (p.z - z0) / (z1 - z0))
}

/// `solid` shelled to a wall `t` thick (inward, or outward for `t`
/// below nought), open at its faces where `open` says, the walls' corners
/// rounded or kept `sharp`.
pub fn shelled(solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool, sharp: bool) -> Built {
    let faces = faces_at(solid, open);
    done(thickened(solid, -t, Some(&faces), sharp))
}

/// `solid` hollowed to a closed wall `t` thick.
pub fn hollowed(solid: &Solid, t: f64) -> Built {
    done(thickened(solid, -t, Some(&[]), false))
}

/// The cone on the z axis with its base of radius 6 at z = 0 and its
/// apex at z = 12, its tip rounded by the ball of radius 1 tangent to
/// its side: turned from its half-section, the side running into an arc
/// about the ball's center (0, 12 − √5) at the tangent point (2/√5,
/// 12 − 4/√5).
pub fn ball_tipped_cone(s: &mut Scene) -> Built {
    use crate::scene::Piece;
    let root5 = 5f64.sqrt();
    let centre = [0.0, 12.0 - root5];
    setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [6.0, 0.0]),
            (Piece::Line, [2.0 / root5, 12.0 - 4.0 / root5]),
            (
                Piece::Arc {
                    center: centre,
                    clockwise: false,
                },
                [0.0, centre[1] + 1.0],
            ),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))
}

/// The cone frustum on the z axis from the disk of radius 6 at z = 0 to
/// the disk of radius 3 at z = 6, its rims at the heights `rims` rounded
/// to radius 3/2.
pub fn rounded_frustum(s: &mut Scene, rims: &[f64]) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 6.0), 0.0)?;
    let edges = pick(&cone, |a, m, b| {
        rims.iter().any(|z| near(m.z, *z)) && near(radius(a), radius(b)) && radius(m) > 1.0
    });
    blended(&cone, &edges, &round(1.5), true)
}

/// The cylinder of radius 6 on the z axis from z = 0 to z = 10, its
/// rims at the heights `rims` rounded to radius 2.
pub fn rounded_puck(s: &mut Scene, rims: &[f64]) -> Built {
    let puck = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 6.0, 0.0)?;
    let edges = pick(&puck, |_, m, _| {
        rims.iter().any(|z| near(m.z, *z)) && near(radius(m), 6.0)
    });
    blended(&puck, &edges, &round(2.0), true)
}

/// The L-shaped block of the shell cases opened at its step: the polygon
/// through (0, 0), (20, 0), (20, 20), (15, 20), (15, 5) and (0, 5),
/// extruded 20 along +z.
pub fn tall_l(s: &mut Scene) -> Built {
    let short = block(s, [0.0; 3], [20.0, 5.0, 20.0])?;
    let tall = block(s, [15.0, 0.0, 0.0], [20.0, 20.0, 20.0])?;
    apply(Op::Union, &short, &tall)
}
