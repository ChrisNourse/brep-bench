//! Measured roof outline: planes and radii, assembled into native curves.
use brep_kernel::*;
pub fn build() -> Result<BrepSolid, String> {
    let n = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let u = Vec3::new(n.z, 0.0, -n.x);
    let v = Vec3::new(0.0, 1.0, 0.0);
    let h = 38.797324468046355;
    let atop = |p: Vec3| p.add(n.scale(h - n.dot(p)));
    let ca = atop(Vec3::new(-7.589105648637917, 7.284389614462, 38.246018006350134));
    let cf = atop(Vec3::new(12.5547951376, 8.455606804568, 39.783805002183));
    let pa = atop(Vec3::new(-7.631199271279877, 8.682055785289, 37.84011481363101));
    let pf = atop(Vec3::new(12.572355564855679, 9.855495647416, 39.78549587900906));
    let aa = pa.sub(ca).dot(v).atan2(pa.sub(ca).dot(u));
    let af = pf.sub(cf).dot(v).atan2(pf.sub(cf).dot(u));
    let mirror = |p: Vec3| Vec3::new(p.x, -p.y, p.z);
    let arc = |c: Vec3, a: f64, b: f64| make_arc(c, u, v, 1.4, a, b)?.reversed();
    let back = ca.sub(u.scale(1.4));
    let front = cf.add(u.scale(1.4));
    let curves = vec![
        arc(ca, aa, std::f64::consts::PI)?,
        make_line(pa, pf)?,
        arc(cf, 0.0, af)?,
        make_line(front, mirror(front))?,
        arc(mirror(cf), -af, 0.0)?,
        make_line(mirror(pf), mirror(pa))?,
        arc(mirror(ca), -std::f64::consts::PI, -aa)?,
        make_line(mirror(back), back)?,
    ];
    let raw = extrude_profile_brep(&curves, n.scale(-1.0), 3.0)?;
    let edges = raw
        .edges
        .iter()
        .filter(|e| {
            [e.t0, e.t1].iter().all(|t| e.curve.evaluate(*t).map(|p| (n.dot(p) - h).abs() < 1e-7).unwrap_or(false))
        })
        .map(|e| e.curve.evaluate((e.t0 + e.t1) * 0.5))
        .collect::<Result<Vec<_>, _>>()?;
    let body = fillet_edges(&raw, &edges, None, 0.4, false, None)?;
    Ok(body)
}
