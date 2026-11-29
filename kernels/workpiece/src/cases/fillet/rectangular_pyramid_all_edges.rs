//! A pyramid on the rectangle from (−10, −6, 0) to (10, 6, 0) in the plane z = 0, its apex at (0,
//! 0, 12): five faces, the base and four triangles, and eight edges. Round all eight edges to
//! radius 3/2.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The block over the base, less what is outside each of the four
    // sides' planes: through a base edge and the apex.
    let mut pyramid = block(s, [-10.0, -6.0, 0.0], [10.0, 6.0, 12.0])?;
    let apex = Point3::new(0.0, 0.0, 12.0);
    for foot in [
        Point3::new(10.0, 0.0, 0.0),
        Point3::new(-10.0, 0.0, 0.0),
        Point3::new(0.0, 6.0, 0.0),
        Point3::new(0.0, -6.0, 0.0),
    ] {
        // Out of the side: square to its edge on the base and to the
        // line up to the apex.
        let along = foot.cross(Point3::Z);
        let out = (apex - foot).cross(along).normalize();
        let out = if out.dot(foot) < 0.0 { -out } else { out };
        let far = 100.0;
        let turn = DQuat::from_rotation_arc(Point3::Z, out);
        let at = foot + out * (far / 2.0);
        let beyond = setup(s.cube(at.to_array(), [far * 2.0, far * 2.0, far], turn))?;
        pyramid = apply(Op::Cut, &pyramid, &beyond)?;
    }
    blended(&pyramid, &pick(&pyramid, |_, _, _| true), &round(1.5), true)
}
