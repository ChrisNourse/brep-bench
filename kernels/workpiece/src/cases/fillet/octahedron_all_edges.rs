//! The octahedron |x| + |y| + |z| ≤ 10: its six corners on the axes, 10 from the origin, such as
//! (10, 0, 0), and its eight faces equilateral triangles, such as the one in the plane x + y + z =
//! 10. Round all twelve of its edges to radius 2. Four rounds meet at each corner.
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
    blended(&solid, &pick(&solid, |_, _, _| true), &round(2.0), true)
}
