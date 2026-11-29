//! A sheet of two flat faces meeting at 60° along a crease: the floor, the rectangle in the xy
//! plane from (0, 0, 0) to (10, 8, 0), and the wall, the rectangle through (0, 0, 0), (0, 8, 0),
//! (5, 8, 5√3) and (5, 0, 5√3), which rises from the floor's edge along the y axis at 60° to the
//! floor, leaning over it. They share the edge from (0, 0, 0) to (0, 8, 0).
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The wedge between the floor and the wall: two of its faces are the sheet.
    let root3 = 3f64.sqrt();
    let slab = block(s, [0.0; 3], [10.0, 8.0, 5.0 * root3])?;
    let wedge = behind(&slab, Point3::ZERO, Point3::new(-root3, 0.0, 1.0))?;
    let mut sheet = faces_at(&wedge, |p| near(p.z, 0.0));
    sheet.extend(faces_at(&wedge, |p| near(p.z, root3 * p.x)));
    done(thicken(&wedge, &sheet, 1.0, false, true))
}
