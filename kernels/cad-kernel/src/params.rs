//! A parameterized case's numbers (a prototype): the harness gives an instance of the case's
//! parameters as one flat JSON object of numbers in `BREP_BENCH_PARAMS`; a name it does not give
//! keeps the case's own value, so with nothing set an implementation builds the public instance.
use cad_kernel::util::json::{parse, Json};

pub fn param(name: &str, default: f64) -> f64 {
    let text = std::env::var("BREP_BENCH_PARAMS").unwrap_or_default();
    if text.trim().is_empty() {
        return default;
    }
    let given = parse(&text).unwrap_or_else(|e| panic!("BREP_BENCH_PARAMS: {e}"));
    given.get(name).map(Json::as_f64).unwrap_or(default)
}
