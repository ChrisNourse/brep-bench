//! Measured straight roof-edge profiles and their native ruled sheets.
#![doc = " Roof-side profile measurements: cylinder centres, axes and tangency points measured"]
#![doc = " from the Benchy reference's four lower roof sides. Runtime construction uses only"]
#![doc = " these numbers and native circular arcs; it reads no reference file or faces."]
use brep_kernel::{face_from_surface, make_arc, BrepSolid, NurbsCurve, NurbsSurface, Vec3};
struct Profile {
    axis: [f64; 3],
    centres: [[f64; 3]; 2],
    points: [[f64; 3]; 3],
    range: [f64; 2],
}
const PROFILES: [Profile; 4] = [
    Profile {
        axis: [6.0000000000000001e-17, -1.0, 1.0000000000000001e-17],
        centres: [
            [-8.4284163589389998, -3.5999999999999998e-16, 34.397857471972003],
            [-8.3335500229889998, -3.4284721542837001e-16, 35.543937913435002],
        ],
        points: [
            [-7.6786733652079997, 0.0, 34.417490183203],
            [-8.3665470094060002, 0.0, 35.145301238144],
            [-8.7317085023359997, 0.0, 35.505599612426998],
        ],
        range: [-7.169184668183, 7.169184668183],
    },
    Profile {
        axis: [-0.99373685216200003, -0.057717092078630003, -0.095685975653560004],
        centres: [
            [-3.028409684358, 8.664899580118, 34.917818974927997],
            [-3.1301416402483437, 8.53052219589798, 36.055401203938963],
        ],
        points: [
            [-2.9868214257854229, 7.9163109257827573, 34.937451686159271],
            [-3.0947566121066235, 8.5772621556266539, 35.659720428630401],
            [-3.1531221898566777, 8.9298553875626503, 36.053188428688394],
        ],
        range: [-15.756595768258833, 4.2493314116828218],
    },
    Profile {
        axis: [0.99373685216200003, -0.057717092078630003, 0.095685975653560004],
        centres: [
            [-3.028409684358, -8.664899580118, 34.917818974927997],
            [-3.1301416402483437, -8.53052219589798, 36.055401203938963],
        ],
        points: [
            [-2.9868214257778281, -7.916310925782641, 34.937451686158376],
            [-3.0947566121142041, -8.5772621556267126, 35.659720428631189],
            [-3.1531221898642707, -8.9298553875627675, 36.053188428689282],
        ],
        range: [-4.2493314116828218, 15.756595768258833],
    },
    Profile {
        axis: [6.0000000000000001e-17, 1.0, 1.0000000000000001e-17],
        centres: [
            [13.960188096986, -1.02e-15, 36.553634885504998],
            [13.761384992045, -1.0193986726038001e-15, 37.686320775531001],
        ],
        points: [
            [13.212500096686, -1.7763568394002505e-15, 36.612479207299998],
            [13.830533898112, -1.7763568394002505e-15, 37.292343074652003],
            [14.159543471392, -1.7763568394002505e-15, 37.724659076538998],
        ],
        range: [-8.3325970349609975, 8.332597034961001],
    },
];
fn v(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0], p[1], p[2])
}
fn arc(c: Vec3, d: Vec3, a: Vec3, b: Vec3, r: f64) -> Result<NurbsCurve, String> {
    let x = a.sub(c).normalized()?;
    let mut y = d.cross(x).normalized()?;
    let q = b.sub(c);
    let mut angle = q.dot(y).atan2(q.dot(x));
    if angle < 0.0 {
        y = y.scale(-1.0);
        angle = -angle;
    }
    make_arc(c, x, y, r, 0.0, angle)
}
#[doc = " Eight native sheets, two circular-arc extrusions per straight side."]
#[doc = " Their ends are provisional normal section planes; corner joins are built separately."]
pub fn straight_sheets() -> Result<Vec<BrepSolid>, String> {
    let mut out = Vec::new();
    for p in &PROFILES {
        let d = v(p.axis).normalized()?;
        for i in 0..2 {
            let curve = arc(v(p.centres[i]), d, v(p.points[i]), v(p.points[i + 1]), [0.75, 0.4][i])?;
            let rows = curve
                .control_points
                .iter()
                .map(|cp| {
                    p.range
                        .iter()
                        .map(|t| {
                            let mut q = *cp;
                            q.x += d.x * t * q.w;
                            q.y += d.y * t * q.w;
                            q.z += d.z * t * q.w;
                            q
                        })
                        .collect()
                })
                .collect();
            let surface = NurbsSurface::new(curve.degree, 1, curve.knots.clone(), vec![0.0, 0.0, 1.0, 1.0], rows)?;
            out.push(face_from_surface(&surface)?);
        }
    }
    Ok(out)
}
#[doc = " Close a lower roof surface upward to the measured top plane with native ruled sides."]
#[doc = " These are construction volumes, subsequently united with the cabin and corner volumes."]
pub fn volume_to_top(surface: &NurbsSurface) -> Result<BrepSolid, String> {
    let normal = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let height = 38.797324468046355;
    let project = |p: brep_kernel::Vec4| {
        let mut q = p;
        let shift = height * p.w - normal.x * p.x - normal.y * p.y - normal.z * p.z;
        q.x += normal.x * shift;
        q.y += normal.y * shift;
        q.z += normal.z * shift;
        {}
        q
    };
    let mut top = surface.clone();
    for row in &mut top.control_points {
        for p in row {
            *p = project(*p);
        }
    }
    let bridge = |c: NurbsCurve| -> Result<BrepSolid, String> {
        let rows = c.control_points.iter().map(|p| vec![*p, project(*p)]).collect();
        Ok(face_from_surface(&NurbsSurface::new(c.degree, 1, c.knots, vec![0.0, 0.0, 1.0, 1.0], rows)?)?)
    };
    let [u0, u1] = surface.domain_u()?;
    let [v0, v1] = surface.domain_v()?;
    let boundary = vec![
        top.iso_curve_v(v0)?,
        top.iso_curve_u(u1)?,
        top.iso_curve_v(v1)?.reversed()?,
        top.iso_curve_u(u0)?.reversed()?,
    ];
    Ok(brep_kernel::solid_from_sheets(
        &[
            face_from_surface(surface)?,
            flat_top(&boundary)?,
            bridge(surface.iso_curve_u(u0)?)?,
            bridge(surface.iso_curve_u(u1)?)?,
            bridge(surface.iso_curve_v(v0)?)?,
            bridge(surface.iso_curve_v(v1)?)?,
        ],
        1e-6,
    )?)
}
#[doc = " Close a natively trimmed lower patch to the roof plane."]
pub fn trimmed_volume_to_top(surface: &NurbsSurface, curves: &[NurbsCurve]) -> Result<BrepSolid, String> {
    let normal = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let project = |p: brep_kernel::Vec4| {
        let mut q = p;
        let shift = 38.797324468046355 * p.w - normal.x * p.x - normal.y * p.y - normal.z * p.z;
        q.x += normal.x * shift;
        q.y += normal.y * shift;
        q.z += normal.z * shift;
        {}
        q
    };
    let mut top = surface.clone();
    for row in &mut top.control_points {
        for p in row {
            *p = project(*p);
        }
    }
    let projected = curves
        .iter()
        .map(|c| {
            let mut c = c.clone();
            for p in &mut c.control_points {
                *p = project(*p);
            }
            c
        })
        .collect::<Vec<_>>();
    let mut sheets = vec![brep_kernel::face_from_surface_trimmed(surface, &[curves.to_vec()])?, flat_top(&projected)?];
    for c in curves {
        let rows = c.control_points.iter().map(|p| vec![*p, project(*p)]).collect();
        sheets.push(face_from_surface(&NurbsSurface::new(
            c.degree,
            1,
            c.knots.clone(),
            vec![0.0, 0.0, 1.0, 1.0],
            rows,
        )?)?);
    }
    Ok(brep_kernel::solid_from_sheets(&sheets, 1e-6)?)
}
#[doc = " Fit a measured corner carrier's end row to its adjacent exact circular side."]
#[doc = " The end weights are retained; only the conic's pole positions and middle weight change."]
pub fn fit_corner_ends(surface: &mut NurbsSurface) -> Result<(), String> {
    for index in [0, surface.control_points.len() - 1] {
        let row = &surface.control_points[index];
        if row.len() != 3 || surface.degree_v != 2 {
            return Err("corner end is not a rational quadratic".into());
        }
        let euclid = |p: brep_kernel::Vec4| Vec3::new(p.x / p.w, p.y / p.w, p.z / p.w);
        let inner = euclid(row[2]);
        let mut best = (f64::INFINITY, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        for p in &PROFILES {
            let axis = v(p.axis).normalized()?;
            for t in p.range {
                let wall = v(p.points[0]).add(axis.scale(t));
                let gap = wall.sub(inner).length();
                if gap < best.0 {
                    best = (gap, v(p.centres[0]).add(axis.scale(t)), axis, wall);
                }
            }
        }
        if best.0 > 1e-3 {
            return Err(format!("corner wall end is {} from an exact side", best.0));
        }
        let centre = best.1;
        let axis = best.2;
        let radial = euclid(row[0]).sub(centre);
        let a = radial.sub(axis.scale(radial.dot(axis))).normalized()?;
        let b = best.3.sub(centre).normalized()?;
        let half = a.add(b).normalized()?;
        let cosine = half.dot(a);
        if cosine < 0.5 {
            return Err("corner end arc too wide".into());
        }
        let weights = [row[0].w, (row[0].w * row[2].w).sqrt() * cosine, row[2].w];
        let points = [centre.add(a.scale(0.75)), centre.add(half.scale(0.75 / cosine)), best.3];
        let fitted = points
            .iter()
            .zip(weights)
            .map(|(p, w)| brep_kernel::Vec4 { x: p.x * w, y: p.y * w, z: p.z * w, w })
            .collect::<Vec<_>>();
        let before = NurbsCurve::new(2, surface.knots_v.clone(), row.clone())?;
        let after = NurbsCurve::new(2, surface.knots_v.clone(), fitted.clone())?;
        let [a, b] = before.domain()?;
        let mut max: f64 = 0.0;
        for k in 0..=32 {
            let t = a + (b - a) * k as f64 / 32.0;
            max = max.max(before.evaluate(t)?.sub(after.evaluate(t)?).length());
        }
        if max > 1e-3 {
            return Err("corner circle fit exceeds source uncertainty".into());
        }
        surface.control_points[index] = fitted;
    }
    Ok(())
}
#[doc = " Build a short transition patch ending on the adjoining measured section."]
#[doc = " Each profile pole follows its own original longitudinal column to that section."]
pub fn fit_short_lip(a: &NurbsSurface, target: &NurbsCurve) -> Result<NurbsSurface, String> {
    if a.degree_v != 2 || target.degree != 2 || a.control_points[0].len() != 3 || target.control_points.len() != 3 {
        return Err("short lip needs quadratic profiles".into());
    }
    let mut columns = Vec::new();
    for j in 0..3 {
        let c = NurbsCurve::new(a.degree_u, a.knots_u.clone(), a.control_points.iter().map(|r| r[j]).collect())?;
        let p = target.control_points[j];
        let foot = brep_kernel::project_point_to_curve(&c, Vec3::new(p.x / p.w, p.y / p.w, p.z / p.w))?;
        if foot.distance > 0.005 {
            return Err("short lip pole misses measured column".into());
        }
        let mut c = c.split(foot.u)?.0;
        let [lo, hi] = c.domain()?;
        for k in &mut c.knots {
            *k = (*k - lo) / (hi - lo);
        }
        columns.push(c);
    }
    let mut knots = columns
        .iter()
        .flat_map(|c| c.knots.iter().copied())
        .filter(|t| *t > 1e-12 && *t < 1.0 - 1e-12)
        .collect::<Vec<_>>();
    knots.sort_by(f64::total_cmp);
    knots.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    for t in knots {
        let count = columns.iter().map(|c| c.knots.iter().filter(|k| (**k - t).abs() < 1e-12).count()).max().unwrap();
        for c in &mut columns {
            let have = c.knots.iter().filter(|k| (**k - t).abs() < 1e-12).count();
            if have < count {
                *c = c.insert_knot(t, count - have)?;
            }
        }
    }
    if columns.iter().any(|c| c.control_points.len() != columns[0].control_points.len()) {
        return Err("short lip knot unification failed".into());
    }
    let mut rows = (0..columns[0].control_points.len())
        .map(|i| columns.iter().map(|c| c.control_points[i]).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let old = rows.last().unwrap();
    let mut end = target.control_points.clone();
    let lambda = ((old[2].w / old[0].w) / (end[2].w / end[0].w)).sqrt();
    let scale = old[0].w / end[0].w;
    for (i, p) in end.iter_mut().enumerate() {
        let f = scale * lambda.powi(i as i32);
        p.x *= f;
        p.y *= f;
        p.z *= f;
        p.w *= f;
    }
    *rows.last_mut().unwrap() = end;
    let fitted = NurbsSurface::new(a.degree_u, 2, columns[0].knots.clone(), a.knots_v.clone(), rows)?;
    let [v0, v1] = a.domain_v()?;
    let mut max: f64 = 0.0;
    for i in 0..=12 {
        for j in 0..=12 {
            let p = fitted.evaluate(i as f64 / 12.0, v0 + (v1 - v0) * j as f64 / 12.0)?;
            max = max.max(brep_kernel::project_point_to_surface(a, p)?.distance);
        }
    }
    if max > 0.005 {
        return Err("short lip fit exceeds measured source slack".into());
    }
    Ok(fitted)
}
fn flat_top(boundary: &[NurbsCurve]) -> Result<BrepSolid, String> {
    let n = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let u = Vec3::new(n.z, 0.0, -n.x);
    let v = Vec3::new(0.0, 1.0, 0.0);
    let plane =
        brep_kernel::make_plane(n.scale(38.797324468046355).sub(u.scale(50.0)).sub(v.scale(50.0)), u, v, 100.0, 100.0)?;
    Ok(brep_kernel::face_from_surface_trimmed(&plane, &[boundary.to_vec()])?)
}
