//! The ball of radius 5 centred on the origin between the planes z = −3 and z = 3, shrunk by 1:
//! every point at least 1 from its outside, the ball of radius 4 between z = −2 and z = 2.
use kentron::offset::{self, Join};
use kentron::primitives::Sphere;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // the sphere's zone between the latitudes of the two planes, closed by two discs
    let cut = (3.0f64 / 5.0).asin();
    let barrel = Sphere::new(5.0).with_latitudes(-cut, cut).build(m)?;
    offset::shape(m, barrel, -1.0, Join::Arc)
}
