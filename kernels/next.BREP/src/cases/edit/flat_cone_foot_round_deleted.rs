//! The flat cone on the z axis, its base the disk of radius 6.5 at z = 0 and its apex at
//! (0, 0, 3.5), its foot rim rounded to radius 0.15; then the round deleted, the base and the side
//! run on to meet in the rim again: the cone.
//!
//! The solid is made as the case says; then the kernel's `delete_faces_and_heal` deletes the face.
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{delete_faces_and_heal, fillet_edges, make_cone_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, height, round) = (6.5f64, 3.5f64, 0.15f64);
    let cone = make_cone_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), radius, 0.0, height)?;
    let rounded = fillet_edges(&cone, &[p(radius, 0.0, 0.0)], None, round, false, None)?;
    // the round halfway round its tube, toward the old rim: from the tube's centre along the
    // bisector of the base's normal (0, 0, −1) and the side's (3.5, 0, 6.5)/√54.5
    let slant = (radius * radius + height * height).sqrt();
    let centre = radius - round * (radius + slant) / height;
    let (bx, bz) = (height / slant, radius / slant - 1.0);
    let length = (bx * bx + bz * bz).sqrt();
    let middle = p(centre + round * bx / length, 0.0, round + round * bz / length);
    let face = face_at(&rounded, middle)?;
    Ok(delete_faces_and_heal(&rounded, &[face])?)
}
