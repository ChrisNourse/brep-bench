#![warn(dead_code)]
#![doc = " Native Benchy construction from measured dimensions, profile curves and control nets."]
#![doc = " Measurements come from the benchmark's reference STEP. No reference file, face,"]
#![doc = " trim topology or model is read or imported at runtime."]
use brep_kernel::BrepSolid;
type Refusal = String;
#[path = "model.rs"]
mod model;
#[path = "roof.rs"]
mod native_roof;
pub fn build() -> Result<BrepSolid, String> {
    let solid = model::build()?;
    let issues = solid.validate();
    if solid.shells.len() != 1 || !issues.is_empty() {
        return Err(format!("Benchy must be one validated shell: {issues:?}"));
    }
    Ok(solid)
}
