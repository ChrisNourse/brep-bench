use brep_kernel::{
    boolean_operation_nary, extrude_profile_brep, make_arc, make_line, thicken_faces, BooleanOperation, BrepSolid,
    NurbsCurve, Vec3, Vec4,
};
pub fn panel() -> Result<BrepSolid, String> {
    let controls = [
        [-25.0, 0.0],
        [-26.57777641107, 3.312625466187],
        [-29.69677916398, 9.861137584807],
        [-30.07483415706, 19.999488379495],
        [-30.02492292061, 26.66940917105],
        [-30.0, 30.0],
    ];
    let curve = NurbsCurve::new(
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.33885526461, 0.669860758304, 1.0, 1.0, 1.0, 1.0],
        controls.iter().map(|p| Vec4::from_point(Vec3::new(p[0], -8.0, p[1]), 1.0)).collect(),
    )?;
    let a = curve.evaluate(0.0)?;
    let b = curve.evaluate(1.0)?;
    let upper = Vec3::new(-20.0, -8.0, 30.0);
    let lower = Vec3::new(-20.0, -8.0, 0.0);
    let mut witness = curve.evaluate(0.22)?;
    witness.y = 0.0;
    let body = extrude_profile_brep(
        &[curve, make_line(b, upper)?, make_line(upper, lower)?, make_line(lower, a)?],
        Vec3::new(0.0, 1.0, 0.0),
        16.0,
    )?;
    let direction = Vec3::new(0.923685292969278, 0.0, 0.38315203190411556);
    let across = Vec3::new(0.0, 1.0, 0.0);
    let up = Vec3::new(-direction.z, 0.0, direction.x);
    let bottom = 15.280047115062693;
    let top = bottom + 3.0;
    let r = 0.5;
    let p = |y: f64, t: f64| direction.scale(-25.0).add(across.scale(y)).add(up.scale(t));
    let outline = vec![
        make_line(p(-6.5, bottom), p(6.5, bottom))?,
        make_arc(p(6.5, bottom + r), across, up, r, -std::f64::consts::FRAC_PI_2, 0.0)?,
        make_line(p(7.0, bottom + r), p(7.0, top - r))?,
        make_arc(p(6.5, top - r), across, up, r, 0.0, std::f64::consts::FRAC_PI_2)?,
        make_line(p(6.5, top), p(-6.5, top))?,
        make_arc(p(-6.5, top - r), across, up, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI)?,
        make_line(p(-7.0, top - r), p(-7.0, bottom + r))?,
        make_arc(p(-6.5, bottom + r), across, up, r, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2)?,
    ];
    let domain = extrude_profile_brep(&outline, direction, 4.0)?;
    let trimmed = boolean_operation_nary(&[body, domain], BooleanOperation::Intersect)?;
    Ok(thicken_faces(&trimmed, &[witness], 0.1)?)
}
#[path = "stern_glyphs.rs"]
mod stern_glyphs;
pub fn build() -> Result<BrepSolid, String> {
    let mut operands = vec![panel()?];
    operands.extend(stern_glyphs::cutters()?);
    Ok(boolean_operation_nary(&operands, BooleanOperation::Subtract)?)
}
