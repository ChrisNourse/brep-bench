//! The cylinder of radius 7.5 on the z axis from z = −15 to 15, united with the cylinder of radius
//! 7.5 whose axis runs 30 from (−10, −8, 5) along (6, 3, −1).
use springrep::boolean::union;
use springrep::topo::Brep;

use crate::shared::boolean::rod;
use crate::shared::e;

pub fn build() -> Result<Brep, String> {
    let upright = rod([0., 0., -15.], [0., 0., 1.], 7.5, 30., "upright")?;
    let askew = rod([-10., -8., 5.], [6., 3., -1.], 7.5, 30., "askew")?;
    union(&upright, &askew).map_err(e)
}
