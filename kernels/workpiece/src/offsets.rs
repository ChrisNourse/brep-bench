//! Helpers of the offset, thicken and draft cases: the solids they start from, and how they grow,
//! shrink and draft them.
use crate::prelude::*;

/// `solid` grown by `d`, its edges rounded (shrunk, for less than nothing).
pub fn grown(solid: &Solid, d: f64) -> Built {
    done(thickened(solid, d, None, false))
}

/// `solid` stretched along x, y and z about the origin.
pub fn stretched(solid: &Solid, by: [f64; 3]) -> Built {
    let most = by.into_iter().fold(1.0, f64::max);
    made(solid.mapped(&|p| p * Point3::from_array(by), false, most))
}

/// The circular edges of `solid` of radius `r` about the z axis at the height `z`.
pub fn rim(solid: &Solid, r: f64, z: f64) -> Vec<usize> {
    pick(solid, |a, m, b| {
        [a, m, b]
            .iter()
            .all(|p| near(p.z, z) && near(libm::hypot(p.x, p.y), r))
    })
}

/// The vertical edges of `solid` along the line through (`x`, `y`).
pub fn upright_edge(solid: &Solid, x: f64, y: f64) -> Vec<usize> {
    pick(solid, |a, _, b| {
        near(a.x, x) && near(a.y, y) && near(b.x, x) && near(b.y, y)
    })
}

/// The vertical edges of `solid`.
pub fn upright_edges(solid: &Solid) -> Vec<usize> {
    pick(solid, |a, _, b| near(a.x, b.x) && near(a.y, b.y))
}

/// The union of the blocks between the corners `parts`.
pub fn blocks(s: &mut Scene, parts: &[([f64; 3], [f64; 3])]) -> Built {
    let mut all = block(s, parts[0].0, parts[0].1)?;
    for (lo, hi) in &parts[1..] {
        let next = block(s, *lo, *hi)?;
        all = apply(Op::Union, &all, &next)?;
    }
    Ok(all)
}

/// The block between two corners with its vertical edges rounded to `radius`.
pub fn rounded_block(s: &mut Scene, lo: [f64; 3], hi: [f64; 3], radius: f64) -> Built {
    let whole = block(s, lo, hi)?;
    blended(&whole, &upright_edges(&whole), &round(radius), false)
}

/// What the half-section through `corners` (distance from the z axis, height) sweeps turning
/// about the z axis.
pub fn turned_z(s: &mut Scene, corners: &[[f64; 2]]) -> Built {
    setup(s.turned([0.0; 3], upright(), corners, None, None))
}

/// The part of `solid` behind the plane through `origin` square to `normal`.
pub fn behind(solid: &Solid, origin: Point3, normal: Point3) -> Built {
    let [_, behind] = workpiece_shape::halves(solid, origin, normal)
        .map_err(|why| Grade::Crashed(format!("setup: {why:#}")))?;
    Ok(behind)
}

/// The cylinder of radius 3 about the z axis from z = −10 up to where the plane
/// z = x·tan `degrees` cuts it.
pub fn slant_cut(s: &mut Scene, degrees: f64) -> Built {
    let whole = rod(s, 2, [0.0, 0.0], -10.0, 10.0, 3.0, 0.0)?;
    let lean = libm::tan(degrees.to_radians());
    behind(&whole, Point3::ZERO, Point3::new(-lean, 0.0, 1.0))
}

/// The prism of the polygon `corners` in the xy plane from z = `from` to `to`.
pub fn prism(corners: &[[f64; 2]], from: f64, to: f64) -> Built {
    use workpiece_core::math::Point2;
    let mut outline = hand::Sided::default();
    for k in 0..corners.len() {
        let next = corners[(k + 1) % corners.len()];
        outline.line(Point2::from_array(corners[k]), Point2::from_array(next));
    }
    let points = outline.points;
    let size = corners
        .iter()
        .map(|p| libm::hypot(p[0], p[1]))
        .fold(to - from, f64::max)
        * 4.0;
    carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::new(0.0, 0.0, from),
        Point3::new(0.0, 0.0, to),
        Point3::Y,
        size,
    )
}

/// `solid` with all its upright sides (the faces not all at one height) drafted by `degrees`,
/// for a pull along +z about the neutral plane z = 0.
pub fn sides_drafted(solid: &Solid, degrees: f64) -> Built {
    let faces: Vec<usize> = (0..solid.faces.len())
        .filter(|&f| {
            let face = &solid.faces[f];
            let mut heights = face.loops.iter().flatten().map(|step| {
                let uv = solid.start(step);
                face.surface.point_at(uv.x, uv.y).z
            });
            let first = heights.next().unwrap_or(0.0);
            heights.any(|z| !near(z, first))
        })
        .collect();
    done(drafted(
        solid,
        &faces,
        Point3::Z,
        Point3::ZERO,
        degrees.to_radians(),
        false,
    ))
}

/// The faces of `solid` that are not all at the height `z`.
pub fn faces_but_at(solid: &Solid, z: f64) -> Vec<usize> {
    let top = faces_at(solid, |p| near(p.z, z));
    (0..solid.faces.len())
        .filter(|f| !top.contains(f))
        .collect()
}

/// A cup's sheet: the cylinder of `radius` from z = 0 up to `height`, its bottom rim bent round
/// by `bend`, without its top: its floor, its bend and its wall.
pub fn cup(
    s: &mut Scene,
    radius: f64,
    bend: f64,
    height: f64,
) -> Result<(Solid, Vec<usize>), Grade> {
    let whole = rod(s, 2, [0.0, 0.0], 0.0, height, radius, 0.0)?;
    let bent = blended(&whole, &rim(&whole, radius, 0.0), &round(bend), false)?;
    let faces = faces_but_at(&bent, height);
    Ok((bent, faces))
}
