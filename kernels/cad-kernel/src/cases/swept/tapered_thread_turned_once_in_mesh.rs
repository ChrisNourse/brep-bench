//! A short tapered worm thread turned once in mesh. The tool and the two
//! turns are the spiroid gear's, with a shorter thread and no blank.
//! Ask for a 0.6 mm envelope tolerance. The kernel chooses the solver.
use crate::gears::{in_mesh, tapered_thread, turn};
use cad_kernel::{sweeps, topo::Brep};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let at = [0., 30., 6.];
    let thread = tapered_thread(at, 30., 40.)?;
    let path = in_mesh(turn(at, [1., 0., 0.], 1.), 1. / 30.);
    sweeps::closed(&thread, &path, [0., TAU], 0.01, 0.6)
        .map_err(|why| format!("the thread's sweep not built: {why:?}"))
}
