//! A cube from the origin to (20, 20, 20) with a notch cut from one corner: the cube from (10, 10,
//! 10) to (20, 20, 20) removed. The notch's three inside faces, on the planes x = 10, y = 10 and z
//! = 10, meet in three concave edges, each 10 long, which all start at the inside corner (10, 10,
//! 10) and run out to the cube's faces x = 20, y = 20 and z = 20.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [20.0; 3])?;
    let notch = block(s, [10.0; 3], [20.0; 3])?;
    let notched = apply(Op::Cut, &cube, &notch)?;
    // The three edges the notch's inside faces meet in.
    let inside = pick(&notched, |a, _, b| {
        let on = |p: Point3| [p.x, p.y, p.z].iter().filter(|c| near(**c, 10.0)).count() >= 2;
        on(a)
            && on(b)
            && [a.x, a.y, a.z, b.x, b.y, b.z]
                .iter()
                .all(|c| *c >= 10.0 - 1e-6)
    });
    blended(&notched, &inside, &round(3.0), true)
}
