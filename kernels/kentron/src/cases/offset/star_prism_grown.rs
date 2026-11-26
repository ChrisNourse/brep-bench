//! The five-pointed star prism, its outline the ten points alternately 10 and 5 from the origin,
//! the first (0, 10), each next 36° further anticlockwise, extruded 2 along +z, grown by 1/2: every
//! point within 1/2 of it. The points' vertical edges become parts of cylinders; the five concave
//! vertical edges at the inside corners stay sharp.
use crate::Refusal;
use crate::shared::shell::plate;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let outline: Vec<(f64, f64)> = (0..10)
        .map(|i| {
            let radius = if i % 2 == 0 { 10.0 } else { 5.0 };
            let angle = (90.0 + 36.0 * i as f64).to_radians();
            (radius * angle.cos(), radius * angle.sin())
        })
        .collect();
    let star = plate(m, &outline, 2.0)?;
    Ok(offset::shape(m, star, 0.5, Join::Arc)?)
}
