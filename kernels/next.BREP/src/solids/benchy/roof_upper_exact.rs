use brep_kernel::*;
#[path = "roof_exact_outline.rs"]
mod exact_outline;
pub fn build(body: BrepSolid, _outline: &BrepSolid) -> Result<BrepSolid, String> {
    let n = Vec3::new(-0.09584575252026, 0.0, 0.995396198367).normalized()?;
    let u = Vec3::new(n.z, 0.0, -n.x);
    let h = 38.797324468046355;
    let clip = super::cell(
        &[
            ([n.x, n.y, n.z], h - 0.4),
            ([n.x, n.y, n.z], h + 10.0),
            ([u.x, u.y, u.z], -50.0),
            ([u.x, u.y, u.z], 50.0),
            ([0.0, 1.0, 0.0], -50.0),
            ([0.0, 1.0, 0.0], 50.0),
        ],
        n.scale(h + 1.0),
    )?;
    let lower = boolean_operation_nary(&[body, clip.clone()], BooleanOperation::Subtract)
        .map_err(|e| format!("native crown lower cut: {e}"))?;
    let upper = boolean_operation_nary(&[exact_outline::build()?, clip], BooleanOperation::Intersect)
        .map_err(|e| format!("native crown upper cut: {e}"))?;
    let joined = boolean_operation_nary(&[lower, upper], BooleanOperation::Union)
        .map_err(|e| format!("native crown join: {e}"))?;
    Ok(joined)
}
