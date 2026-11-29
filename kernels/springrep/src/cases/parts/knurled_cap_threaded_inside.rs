//! A bottle cap on the z axis: the panel, radius 14.75 from z = 10.4 to 11.6, over the skirt from
//! radius 13.85 to 14.75 down to z = 0; 90 flat-topped knurl teeth out to 15.05 round the skirt from
//! z = 1 to 10.2; and an internal thread of pitch 2.7 inside the skirt from z = 2 to 8.8.
use std::f64::consts::{PI, TAU};

use springrep::boolean::{intersection, union_all};
use springrep::math::{Point3, Vec2, Vec3};
use springrep::primitive::cylinder;
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::{Helix, extrude, helix, revolve};
use springrep::topo::Brep;

use crate::shared::parts::{polygon, xz};
use crate::shared::{at, e};

const INSIDE: f64 = 13.85;
const OUTSIDE: f64 = 14.75;
const HEIGHT: f64 = 11.6;
const PANEL: f64 = 1.2;

/// The knurl's ring: the skirt's circle with the 90 teeth standing on every other half pitch of
/// it, less the circle 0.15 inside the skirt's outside, from z = 1 to 10.2.
fn knurl() -> Result<Brep, String> {
    let (teeth, peak, from, to) = (90, OUTSIDE + 0.3, 1., HEIGHT - 1.4);
    let step = TAU / teeth as f64;
    let at_r = |r: f64, a: f64| Vec2::new(r * a.cos(), r * a.sin());
    let mut outline = Vec::new();
    for k in 0..teeth {
        let a = step * k as f64;
        outline.push(NamedSegment::arc(Vec2::ZERO, OUTSIDE, a, step / 2., "skirt"));
        let tooth = [at_r(OUTSIDE, a + 0.5 * step), at_r(peak, a + 0.625 * step), at_r(peak, a + 0.875 * step),
                     at_r(OUTSIDE, a + step)];
        outline.extend(tooth.windows(2).map(|w| NamedSegment::line(w[0], w[1], "tooth")));
    }
    // (springrep gives a circle by its diameter)
    let hole = Profile::circle(Vec2::ZERO, 2. * (OUTSIDE - 0.15)).loops;
    let ring = Profile::outline(outline).with_holes(hole).normalized().map_err(e)?;
    extrude(&ring, &at([0., 0., from]), to - from, "knurl").map_err(e)
}

/// The thread's ridge inside the skirt: its trapezoid in the half-plane y = 0, centred on z = −0.7,
/// reaching 0.25 into the skirt, screwed a turn past each end and kept between z = 2 and 8.8.
fn thread() -> Result<Brep, String> {
    let (pitch, crest, from, to) = (2.7, INSIDE - 1.05, 2., 8.8);
    let base = INSIDE + 0.25;
    let w = |r: f64| pitch / 4. + (r - crest) * 2. / 3f64.sqrt();
    let z = from - pitch;
    let section = polygon(&[(base, z - w(base) / 2.), (crest, z - w(crest) / 2.),
                            (crest, z + w(crest) / 2.), (base, z + w(base) / 2.)], "flank");
    let screw = Helix { origin: Point3::ZERO, axis: Vec3::Z, rise: pitch / (2. * PI), sign: 1. };
    let turns = (to - from + 2. * pitch) / pitch;
    let ridge = helix(&section, &xz(0.)?, &screw, TAU * turns, "ridge").map_err(e)?;
    let between = cylinder(&at([0., 0., from]), base + 1., to - from, "between").map_err(e)?;
    intersection(&ridge, &between).map_err(e)
}

pub fn build() -> Result<Brep, String> {
    let under = HEIGHT - PANEL;
    let section = polygon(&[(0., under), (INSIDE, under), (INSIDE, 0.), (OUTSIDE, 0.), (OUTSIDE, HEIGHT), (0., HEIGHT)], "shell");
    let shell = revolve(&section, &xz(0.)?, Vec3::ZERO, Vec3::Z, TAU, "shell").map_err(e)?;
    let (knurl, thread) = (knurl()?, thread()?);
    union_all(&[&shell, &knurl, &thread]).map_err(e)
}
