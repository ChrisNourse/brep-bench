//! The octahedron |x| + |y| + |z| ≤ 10: its six corners on the axes, 10 from the origin, such as
//! (10, 0, 0), and its eight faces equilateral triangles, such as the one in the plane x + y + z =
//! 10. Chamfer all twelve of its edges, each with the same distance √6 on both of its faces,
//! measured across the face square to the edge: the chamfer of the edge from (10, 0, 0) to (0, 10,
//! 0) is the plane x + y = 8, through the two lines, one on each of its faces, at distance √6 from
//! the edge (on the face x + y + z = 10, the line z = 2). No face closes a corner: each chamfer
//! runs on until it meets the others, so the four at each corner meet in a point, the corner
//! mitered.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // |x| + |y| + |z| ≤ 10: what four slabs across the cube's
    // diagonals share.
    let mut solid: Option<Solid> = None;
    for signs in [
        [1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, -1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ] {
        let across = Point3::from_array(signs).normalize();
        let turn = DQuat::from_rotation_arc(Point3::Z, across);
        let slab = setup(s.cube([0.0; 3], [60.0, 60.0, 20.0 / 3f64.sqrt()], turn))?;
        solid = Some(match solid {
            Some(so_far) => apply(Op::Intersect, &so_far, &slab)?,
            None => slab,
        });
    }
    let solid = solid.expect("four slabs");
    let all = pick(&solid, |_, _, _| true);
    let d = 6f64.sqrt();
    blended(
        &solid,
        &all,
        &flat(d, d),
        false,
    )
}
