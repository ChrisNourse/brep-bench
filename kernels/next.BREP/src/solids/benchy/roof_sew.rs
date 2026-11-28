#![doc = " Join native roof construction volumes across matching internal closure faces."]
use brep_kernel::{BrepSolid, FaceRecord, Vec3};
use std::collections::HashSet;
fn corners(body: &BrepSolid, face: &FaceRecord) -> Vec<Vec3> {
    let ids = face.loops.iter().flat_map(|l| &l.coedges).map(|c| c.edge_id).collect::<HashSet<_>>();
    let ids = body
        .edges
        .iter()
        .filter(|e| ids.contains(&e.id))
        .flat_map(|e| [e.start_vertex_id, e.end_vertex_id])
        .collect::<HashSet<_>>();
    body.vertices.iter().filter(|v| ids.contains(&v.id)).map(|v| v.point).collect()
}
fn matching(a: &FaceRecord, b: &FaceRecord, tol: f64) -> Result<bool, String> {
    let [u0, u1] = a.surface.domain_u()?;
    let [v0, v1] = a.surface.domain_v()?;
    let (u, v) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let p = a.surface.evaluate(u, v)?;
    let foot = brep_kernel::project_point_to_surface(&b.surface, p)?;
    let na = a.surface.normal(u, v)?.scale(if a.same_sense { 1.0 } else { -1.0 });
    let nb = b.surface.normal(foot.u, foot.v)?.scale(if b.same_sense { 1.0 } else { -1.0 });
    if na.dot(nb) > -0.99 {
        return Ok(false);
    }
    let plane = |f: &FaceRecord| {
        f.surface
            .control_points
            .iter()
            .flatten()
            .all(|q| (Vec3::new(q.x / q.w, q.y / q.w, q.z / q.w).sub(p).dot(na)).abs() < 1e-8)
    };
    if plane(a) && plane(b) {
        let boundary = |f: &FaceRecord| -> Result<Vec<brep_kernel::NurbsCurve>, String> {
            let [u0, u1] = f.surface.domain_u()?;
            let [v0, v1] = f.surface.domain_v()?;
            Ok(vec![
                f.surface.iso_curve_u(u0)?,
                f.surface.iso_curve_u(u1)?,
                f.surface.iso_curve_v(v0)?,
                f.surface.iso_curve_v(v1)?,
            ])
        };
        let ca = boundary(a)?;
        let cb = boundary(b)?;
        for (first, second) in [(&ca, &cb), (&cb, &ca)] {
            for c in first {
                let [t0, t1] = c.domain()?;
                for i in 0..=16 {
                    let q = c.evaluate(t0 + (t1 - t0) * i as f64 / 16.0)?;
                    let mut distance = f64::INFINITY;
                    for other in second {
                        distance = distance.min(brep_kernel::project_point_to_curve(other, q)?.distance);
                    }
                    if distance > tol {
                        return Ok(false);
                    }
                }
            }
        }
        return Ok(true);
    }
    for (a, b) in [(a, b), (b, a)] {
        let [u0, u1] = a.surface.domain_u()?;
        let [v0, v1] = a.surface.domain_v()?;
        for i in 0..=4 {
            for j in 0..=4 {
                let p = a.surface.evaluate(u0 + (u1 - u0) * i as f64 / 4.0, v0 + (v1 - v0) * j as f64 / 4.0)?;
                let dist = brep_kernel::project_point_to_surface(&b.surface, p)?.distance;
                if dist > tol {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
pub fn band(parts: &[BrepSolid]) -> Result<BrepSolid, String> {
    let n = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let mut faces = Vec::new();
    for (p, body) in parts.iter().enumerate() {
        for f in body.shells.iter().flat_map(|s| &s.faces) {
            let points = corners(body, f);
            let above = points.iter().filter(|q| (n.dot(**q) - 38.797324468046355).abs() < 1e-6).count();
            if points.len() == 4 && above == 2 {
                faces.push((p, f, points));
            }
        }
    }
    let mut dropped = HashSet::new();
    for i in 0..faces.len() {
        let (pa, a, ca) = &faces[i];
        if dropped.contains(&(*pa, a.id)) {
            continue;
        }
        for (pb, b, cb) in &faces[i + 1..] {
            if pa == pb || dropped.contains(&(*pb, b.id)) {
                continue;
            }
            if !ca.iter().all(|p| cb.iter().any(|q| p.sub(*q).length() < 1e-6)) {
                continue;
            }
            if !matching(a, b, 1e-6)? {
                continue;
            }
            dropped.insert((*pa, a.id));
            dropped.insert((*pb, b.id));
            break;
        }
    }
    let mut sheets = Vec::new();
    for (p, body) in parts.iter().enumerate() {
        let mut sheet = body.clone();
        for sh in &mut sheet.shells {
            sh.faces.retain(|f| !dropped.contains(&(p, f.id)));
        }
        let used = sheet
            .shells
            .iter()
            .flat_map(|sh| &sh.faces)
            .flat_map(|f| &f.loops)
            .flat_map(|lp| &lp.coedges)
            .map(|c| c.edge_id)
            .collect::<HashSet<_>>();
        sheet.edges.retain(|e| used.contains(&e.id));
        let vertices = sheet.edges.iter().flat_map(|e| [e.start_vertex_id, e.end_vertex_id]).collect::<HashSet<_>>();
        sheet.vertices.retain(|v| vertices.contains(&v.id));
        sheets.push(sheet);
    }
    Ok(brep_kernel::solid_from_sheets(&sheets, 1e-6)?)
}
#[doc = " Close the annular roof through a construction fan inside the cabin."]
#[doc = " The fan disappears in the later union with the cabin."]
pub fn fill(
    mut band: BrepSolid,
    mut remaining: Vec<brep_kernel::NurbsCurve>,
    cabin: Option<&BrepSolid>,
) -> Result<BrepSolid, String> {
    use brep_kernel::{NurbsSurface, Vec4};
    let mut curves = vec![remaining.remove(0)];
    while !remaining.is_empty() {
        let c = curves.last().unwrap();
        let end = c.evaluate(c.domain()?[1])?;
        let mut best = (f64::INFINITY, 0, false);
        for (i, c) in remaining.iter().enumerate() {
            for (t, reverse) in [(c.domain()?[0], false), (c.domain()?[1], true)] {
                let distance = c.evaluate(t)?.sub(end).length();
                if distance < best.0 {
                    best = (distance, i, reverse);
                }
            }
        }
        if best.0 > 1e-6 {
            return Err(format!("roof inner chain gap {}", best.0));
        }
        let mut c = remaining.remove(best.1);
        if best.2 {
            c = c.reversed()?;
        }
        curves.push(c);
    }
    for i in 0..curves.len() {
        let next = &curves[(i + 1) % curves.len()];
        let target = next.evaluate(next.domain()?[0])?;
        let c = &mut curves[i];
        if c.evaluate(c.domain()?[1])?.sub(target).length() > 1e-6 {
            return Err("roof inner loop does not close".into());
        }
        let p = c.control_points.last_mut().unwrap();
        p.x = target.x * p.w;
        p.y = target.y * p.w;
        p.z = target.z * p.w;
    }
    let normal = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let height = 38.797324468046355;
    let mut dropped = HashSet::new();
    for face in band.shells.iter().flat_map(|s| &s.faces) {
        let points = corners(&band, face);
        let above = points.iter().filter(|p| (normal.dot(**p) - height).abs() < 1e-6).count();
        if points.len() != 4 || above != 2 {
            continue;
        }
        for edge_id in face.loops.iter().flat_map(|l| &l.coedges).map(|c| c.edge_id) {
            let edge = band.edges.iter().find(|e| e.id == edge_id).unwrap();
            let a = edge.curve.evaluate(edge.t0)?;
            let b = edge.curve.evaluate(edge.t1)?;
            if (normal.dot(a) - height).abs() < 1e-6 || (normal.dot(b) - height).abs() < 1e-6 {
                continue;
            }
            for c in &curves {
                let [t0, t1] = c.domain()?;
                let x = c.evaluate(t0)?;
                let y = c.evaluate(t1)?;
                if !((a.sub(x).length() < 1e-6 && b.sub(y).length() < 1e-6)
                    || (a.sub(y).length() < 1e-6 && b.sub(x).length() < 1e-6))
                {
                    continue;
                }
                let mut same = true;
                for k in 0..=16 {
                    let p = c.evaluate(t0 + (t1 - t0) * k as f64 / 16.0)?;
                    if brep_kernel::project_point_to_curve(&edge.curve, p)?.distance > 1e-6 {
                        same = false;
                        break;
                    }
                }
                if same {
                    dropped.insert(face.id);
                }
            }
        }
    }
    if dropped.len() != curves.len() {
        return Err("roof inner closures not uniquely matched".into());
    }
    for sh in &mut band.shells {
        sh.faces.retain(|f| !dropped.contains(&f.id));
    }
    let used = band
        .shells
        .iter()
        .flat_map(|s| &s.faces)
        .flat_map(|f| &f.loops)
        .flat_map(|l| &l.coedges)
        .map(|c| c.edge_id)
        .collect::<HashSet<_>>();
    band.edges.retain(|e| used.contains(&e.id));
    let used = band.edges.iter().flat_map(|e| [e.start_vertex_id, e.end_vertex_id]).collect::<HashSet<_>>();
    band.vertices.retain(|v| used.contains(&v.id));
    let mut center = Vec3::new(0.0, 0.0, 0.0);
    for c in &curves {
        center = center.add(c.evaluate(c.domain()?[0])?);
    }
    center = center.scale(1.0 / curves.len() as f64).sub(normal.scale(1.0));
    let mut sheets = vec![band];
    let mut top = Vec::new();
    let mut bottoms: Vec<Option<brep_kernel::NurbsCurve>> = vec![None; curves.len()];
    if let Some(cabin) = cabin {
        for (i, c) in curves.iter().enumerate() {
            if c.degree == 1 {
                continue;
            }
            let [t0, t1] = c.domain()?;
            let mid = c.evaluate((t0 + t1) * 0.5)?;
            let mut choices = Vec::new();
            for f in cabin.shells.iter().flat_map(|s| &s.faces) {
                let foot = brep_kernel::project_point_to_surface(&f.surface, mid)?;
                choices.push((foot.distance, f));
            }
            choices.sort_by(|a, b| a.0.total_cmp(&b.0));
            let f = choices[0].1;
            if choices[0].0 > 0.005 {
                return Err("roof inner corner is not on cabin wall".into());
            }
            let edges = f.loops.iter().flat_map(|l| &l.coedges).map(|c| c.edge_id).collect::<HashSet<_>>();
            let mut normals = Vec::new();
            for other in cabin.shells.iter().flat_map(|s| &s.faces) {
                if other.id == f.id || !other.loops.iter().flat_map(|l| &l.coedges).any(|c| edges.contains(&c.edge_id))
                {
                    continue;
                }
                let [u0, u1] = other.surface.domain_u()?;
                let [v0, v1] = other.surface.domain_v()?;
                let q = other.surface.evaluate((u0 + u1) * 0.5, (v0 + v1) * 0.5)?;
                let n = other.surface.normal((u0 + u1) * 0.5, (v0 + v1) * 0.5)?;
                if n.z.abs() > 0.9 {
                    continue;
                }
                if other
                    .surface
                    .control_points
                    .iter()
                    .flatten()
                    .all(|p| Vec3::new(p.x / p.w, p.y / p.w, p.z / p.w).sub(q).dot(n).abs() < 1e-7)
                {
                    normals.push(n);
                }
            }
            if normals.len() != 2 {
                return Err(format!("corner wall needs two planar neighbours, got {}", normals.len()));
            }
            let axis = normals[0].cross(normals[1]).normalized()?;
            if axis.z.abs() < 0.9 {
                return Err("cabin corner axis not upright".into());
            }
            let mut bottom = c.clone();
            for p in &mut bottom.control_points {
                let along = (8.5 * p.w - p.z) / axis.z;
                p.x += along * axis.x;
                p.y += along * axis.y;
                p.z = 8.5 * p.w;
            }
            let mut max: f64 = 0.0;
            for k in 0..=16 {
                let t = t0 + (t1 - t0) * k as f64 / 16.0;
                let point = c.evaluate(t)?;
                max = max.max(brep_kernel::project_point_to_surface(&f.surface, point)?.distance);
            }
            if max > 0.005 {
                return Err("corner wall exceeds measured source slack".into());
            }
            bottoms[i] = Some(bottom);
        }
        for i in 0..curves.len() {
            if bottoms[i].is_some() {
                continue;
            }
            let previous =
                bottoms[(i + curves.len() - 1) % curves.len()].as_ref().ok_or("nonalternating roof boundary")?;
            let next = bottoms[(i + 1) % curves.len()].as_ref().ok_or("nonalternating roof boundary")?;
            bottoms[i] = Some(brep_kernel::make_line(
                previous.evaluate(previous.domain()?[1])?,
                next.evaluate(next.domain()?[0])?,
            )?);
        }
    }
    for (i, c) in curves.into_iter().enumerate() {
        let rows = if let Some(bottom) = &bottoms[i] {
            if bottom.control_points.len() != c.control_points.len() {
                return Err("cabin wall profile mismatch".into());
            }
            c.control_points.iter().zip(&bottom.control_points).map(|(p, q)| vec![*p, *q]).collect()
        } else {
            c.control_points
                .iter()
                .map(|p| vec![*p, Vec4 { x: center.x * p.w, y: center.y * p.w, z: center.z * p.w, w: p.w }])
                .collect()
        };
        sheets.push(brep_kernel::face_from_surface(&NurbsSurface::new(
            c.degree,
            1,
            c.knots.clone(),
            vec![0.0, 0.0, 1.0, 1.0],
            rows,
        )?)?);
        let mut c = c;
        for p in &mut c.control_points {
            let shift = height * p.w - normal.x * p.x - normal.y * p.y - normal.z * p.z;
            p.x += normal.x * shift;
            p.y += normal.y * shift;
            p.z += normal.z * shift;
            {}
        }
        top.push(c);
    }
    let u = Vec3::new(normal.z, 0.0, -normal.x);
    let v = Vec3::new(0.0, 1.0, 0.0);
    let plane =
        brep_kernel::make_plane(normal.scale(height).sub(u.scale(50.0)).sub(v.scale(50.0)), u, v, 100.0, 100.0)?;
    sheets.push(brep_kernel::face_from_surface_trimmed(&plane, &[top])?);
    if cabin.is_some() {
        let plane = brep_kernel::make_plane(
            Vec3::new(-50.0, -50.0, 8.5),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            100.0,
            100.0,
        )?;
        sheets.push(brep_kernel::face_from_surface_trimmed(
            &plane,
            &[bottoms.into_iter().map(Option::unwrap).collect()],
        )?);
    }
    Ok(brep_kernel::solid_from_sheets(&sheets, 1e-6)?)
}
