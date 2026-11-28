use brep_kernel::{make_polyhedron_brep, BrepSolid, Vec3};
type Refusal = String;
fn cell(planes: &[([f64; 3], f64)], inside: Vec3) -> Result<BrepSolid, Refusal> {
    let unit: Vec<(Vec3, f64)> = planes
        .iter()
        .map(|&(n, d)| {
            let v = Vec3::new(n[0], n[1], n[2]);
            let l = v.length();
            let (v, d) = (v.scale(1.0 / l), d / l);
            if v.dot(inside) - d > 0.0 {
                (v.scale(-1.0), -d)
            } else {
                (v, d)
            }
        })
        .collect();
    let mut points: Vec<Vec3> = Vec::new();
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); unit.len()];
    for a in 0..unit.len() {
        for b in a + 1..unit.len() {
            for c in b + 1..unit.len() {
                let (na, nb, nc) = (unit[a].0, unit[b].0, unit[c].0);
                let det = na.dot(nb.cross(nc));
                if det.abs() < 1e-9 {
                    continue;
                }
                let p = nb
                    .cross(nc)
                    .scale(unit[a].1)
                    .add(nc.cross(na).scale(unit[b].1))
                    .add(na.cross(nb).scale(unit[c].1))
                    .scale(1.0 / det);
                if unit.iter().all(|(n, d)| n.dot(p) - d <= 1e-9) {
                    let k = match points.iter().position(|q| q.sub(p).length() < 1e-9) {
                        Some(k) => k,
                        None => {
                            points.push(p);
                            points.len() - 1
                        }
                    };
                    for f in [a, b, c] {
                        if !on[f].contains(&k) {
                            on[f].push(k);
                        }
                    }
                }
            }
        }
    }
    let mut faces = Vec::new();
    for (f, (n, _)) in unit.iter().enumerate() {
        let ids = &on[f];
        if ids.len() < 3 {
            continue;
        }
        let c = ids.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, &k| s.add(points[k])).scale(1.0 / ids.len() as f64);
        let u = points[ids[0]].sub(c).scale(1.0 / points[ids[0]].sub(c).length());
        let w = n.cross(u);
        let mut ordered = ids.clone();
        ordered.sort_by(|&a, &b| {
            let (pa, pb) = (points[a].sub(c), points[b].sub(c));
            pa.dot(w).atan2(pa.dot(u)).total_cmp(&pb.dot(w).atan2(pb.dot(u)))
        });
        faces.push(ordered);
    }
    Ok(make_polyhedron_brep(&points, &faces).map_err(|e| e.to_string())?)
}
fn cabin() -> Result<(BrepSolid, BrepSolid, BrepSolid), Refusal> {
    let middle = Vec3::new(3.0, 0.0, 20.0);
    let deck = ([0.0, 0.0, 1.0], 8.5);
    let roof_top = ([-0.09584575252026, 0.0, 0.995396198367], 38.797324468046355);
    let outer = cell(
        &[
            deck,
            ([0.999657324976, 0.0, 0.02617694830785], -6.775097214215275),
            ([-0.996917333733, 0.0, 0.07845909572786], -10.29918835737619),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -7.1524804598613025),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -7.1524804598613025),
            roof_top,
        ],
        middle,
    )?;
    let roof = cell(
        &[
            ([-0.09584575252026, 0.0, 0.995396198367], { 35.797324468046355 }),
            roof_top,
            ([0.995396198367, 0.0, 0.09584575252026], -5.288448534937341),
            ([-0.995396198367, 0.0, -0.09584575252026], -17.71010407979685),
            ([0.05745137403583, -0.998332979162, 0.005531938123551], -8.896676327317353),
            ([0.05745137403583, 0.998332979162, 0.005531938123551], -8.896676327317353),
        ],
        Vec3::new(3.0, 0.0, 37.5),
    )?;
    let normal = Vec3::new(-0.09584575252026, 0.0, 0.995396198367);
    let mut corners = Vec::new();
    for edge in &roof.edges {
        let p = edge.curve.evaluate(edge.t0)?;
        let q = edge.curve.evaluate(edge.t1)?;
        let delta = q.sub(p);
        if delta.cross(normal).length() < 1e-8 && delta.length() > 1.0 {
            corners.push(p.add(q).scale(0.5));
        }
    }
    if corners.len() != 4 {
        return Err(format!("roof expected four corner edges, got {}", corners.len()));
    }
    let roof = brep_kernel::fillet_edges(&roof, &corners, None, 1.4, false, None)
        .map_err(|e| format!("roof corner rounds: {e}"))?;
    let room = cell(
        &[
            deck,
            ([0.0, 0.0, 1.0], 36.6136507064),
            ([-0.999657324976, 0.0, -0.02617694830785], 4.775097214215193),
            ([-0.996917333733, 0.0, 0.07845909572786], -8.299188357376673),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -5.152480459862143),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -5.152480459862143),
        ],
        middle,
    )?;
    Ok((outer, roof, room))
}
#[path = "roof_corner_nets.rs"]
mod roof_corner_nets;
#[path = "roof_profiles.rs"]
mod roof_profiles;
#[path = "roof_sew.rs"]
mod roof_sew;
#[path = "roof_upper_exact.rs"]
mod roof_upper;
fn native_roof() -> Result<BrepSolid, String> {
    let (outer, _roof, _room) = cabin()?;
    let corners = outer
        .edges
        .iter()
        .filter_map(|e| {
            let a = e.curve.evaluate(e.t0).ok()?;
            let b = e.curve.evaluate(e.t1).ok()?;
            if (a.z - b.z).abs() > 20.0 {
                e.curve.evaluate((e.t0 + e.t1) * 0.5).ok()
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    if corners.len() != 4 {
        return Err("expected four cabin corners".into());
    }
    let outer = { brep_kernel::fillet_edges(&outer, &corners, None, 0.5, false, None)? };
    let mut parts = vec![outer];
    for sheet in roof_profiles::straight_sheets()? {
        parts.push(roof_profiles::volume_to_top(&sheet.shells[0].faces[0].surface)?);
    }
    let mut nets = roof_corner_nets::surfaces()?;
    {
        {
            for surface in &mut nets[..4] {
                roof_profiles::fit_corner_ends(surface)?;
            }
        }
    }
    {
        {
            for (short, long, sv, lv) in [(12usize, 11usize, 1usize, 0usize), (13, 14, 0, 1)] {
                let a = &nets[short];
                let b = &nets[long];
                {
                    {
                        let mut curve = b.iso_curve_u(b.domain_u()?[1])?;
                        if sv != lv {
                            curve = curve.reversed()?;
                        }
                        nets[short] = roof_profiles::fit_short_lip(a, &curve)?;
                        continue;
                    }
                }
            }
        }
    }
    for (index, surface) in nets.clone().into_iter().enumerate() {
        if index < 4 {
            let [u0, u1] = surface.domain_u()?;
            let [_, v1] = surface.domain_v()?;
            let mut boundary = Vec::new();
            for k in (4 + index * 3)..(7 + index * 3) {
                let [a, b] = nets[k].domain_v()?;
                let mut choices = Vec::new();
                for v in [a, b] {
                    let c = nets[k].iso_curve_v(v)?;
                    let [a, b] = c.domain()?;
                    let p = c.evaluate((a + b) * 0.5)?;
                    let foot = brep_kernel::project_point_to_surface(&surface, p)?;
                    choices.push((foot.distance, c));
                }
                choices.sort_by(|a, b| a.0.total_cmp(&b.0));
                boundary.push(choices.remove(0).1);
            }
            let e0 = surface.iso_curve_u(u0)?;
            let e1 = surface.iso_curve_u(u1)?;
            let mut endpoints = Vec::new();
            for c in &boundary {
                for t in c.domain()? {
                    endpoints.push(c.evaluate(t)?);
                }
            }
            for edge in [e0, e1] {
                let mut feet = endpoints
                    .iter()
                    .map(|p| brep_kernel::project_point_to_curve(&edge, *p))
                    .collect::<Result<Vec<_>, String>>()?;
                feet.sort_by(|a, b| a.distance.total_cmp(&b.distance));
                let foot = &feet[0];
                if foot.distance > 1e-6 {
                    return Err("corner-to-side end outside join tolerance".into());
                }
                boundary.push(edge.split(foot.u)?.1);
            }
            boundary.push(surface.iso_curve_v(v1)?);
            let mut remaining = boundary;
            let mut ordered = vec![remaining.remove(0)];
            while !remaining.is_empty() {
                let prev = ordered.last().unwrap();
                let end = prev.evaluate(prev.domain()?[1])?;
                let mut best = (f64::INFINITY, 0, false);
                for (i, c) in remaining.iter().enumerate() {
                    let [a, b] = c.domain()?;
                    for (t, reverse) in [(a, false), (b, true)] {
                        let d = c.evaluate(t)?.sub(end).length();
                        if d < best.0 {
                            best = (d, i, reverse);
                        }
                    }
                }
                if best.0 > 1e-6 {
                    return Err("corner boundary gap".into());
                }
                let mut c = remaining.remove(best.1);
                if best.2 {
                    let [a, b] = c.domain()?;
                    c.control_points.reverse();
                    c.knots = c.knots.iter().rev().map(|t| a + b - t).collect();
                }
                ordered.push(c);
            }
            for i in 0..ordered.len() {
                let next = &ordered[(i + 1) % ordered.len()];
                let target = next.evaluate(next.domain()?[0])?;
                let c = &mut ordered[i];
                let endpoint = c.evaluate(c.domain()?[1])?;
                if endpoint.sub(target).length() > 1e-6 {
                    return Err("corner endpoint incidence exceeds join tolerance".into());
                }
                let p = c.control_points.last_mut().unwrap();
                p.x = target.x * p.w;
                p.y = target.y * p.w;
                p.z = target.z * p.w;
            }
            parts.push(roof_profiles::trimmed_volume_to_top(&surface, &ordered)?);
            continue;
        }
        {}
        parts.push(roof_profiles::volume_to_top(&surface)?);
    }
    {
        {
            let band = roof_sew::band(&parts[1..])?;
            {
                {
                    let mut curves = Vec::new();
                    for (i, sheet) in roof_profiles::straight_sheets()?.into_iter().enumerate() {
                        if i % 2 == 0 {
                            let s = &sheet.shells[0].faces[0].surface;
                            curves.push(s.iso_curve_u(s.domain_u()?[0])?);
                        }
                    }
                    for s in &nets[..4] {
                        curves.push(s.iso_curve_v(s.domain_v()?[1])?);
                    }
                    let mut roof = roof_sew::fill(band, curves, {
                        {
                            Some(&parts[0])
                        }
                    })?;
                    {
                        {
                            roof = roof_upper::build(roof, &_roof)?;
                        }
                    }
                    {}
                    {}
                    {}
                    return Ok(roof);
                }
            }
        }
    }
}
pub fn build() -> Result<BrepSolid, String> {
    native_roof()
}
