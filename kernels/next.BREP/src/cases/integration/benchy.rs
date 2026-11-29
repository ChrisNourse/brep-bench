//! The complete boat, constructed natively from measured dimensions and profiles.
pub fn build() -> Result<brep_kernel::BrepSolid, String> {
    crate::solids::benchy::build()
}
