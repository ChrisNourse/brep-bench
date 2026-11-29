//! The bent sheet of `thicken/bent-flange`: the profile in the xz plane that runs along the line
//! from (−10, 0, 0) to (0, 0, 0), then around the quarter circle of radius 2 about (0, 0, 2) to (2,
//! 0, 2), then up the line to (2, 0, 12), swept along +y from y = 0 to y = 8. It is three faces,
//! meeting tangentially: a flat floor, a bend that is a quarter of a cylinder of radius 2 about the
//! line through (0, ·, 2) along y, and a flat upright wall.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let solid = block(s, [-10.0, 0.0, 0.0], [2.0, 8.0, 12.0])?;
    let bend = pick(&solid, |a, _, b| {
        near(a.x, 2.0) && near(b.x, 2.0) && near(a.z, 0.0) && near(b.z, 0.0)
    });
    let bent = blended(&solid, &bend, &round(2.0), false)?;
    let sheet = |p: Point3| {
        near(p.z, 0.0)
            || near(p.x, 2.0)
            || near(libm::hypot(p.x - 0.0, p.z - 2.0), 2.0)
                && p.x >= -1e-9
                && p.z <= 2.0 + 1e-9
    };
    let mut faces = faces_at(&bent, |p| near(p.z, 0.0));
    faces.extend(faces_at(&bent, |p| near(p.x, 2.0)));
    faces.extend(faces_at(&bent, |p| {
        near(libm::hypot(p.x, p.z - 2.0), 2.0) && !near(p.z, 0.0) | !near(p.x, 2.0)
    }));
    let _ = sheet;
    faces.sort_unstable();
    faces.dedup();
    let d = -3.0;
    done(thicken(&bent, &faces, d, false, false))
}
