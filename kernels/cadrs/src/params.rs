//! A parameterized case's numbers (a prototype): the harness gives an instance of the case's
//! parameters as one flat JSON object of numbers in `BREP_BENCH_PARAMS`; a name it does not give
//! keeps the case's own value, so with nothing set an implementation builds the public instance.

pub fn param(name: &str, default: f64) -> f64 {
    let text = std::env::var("BREP_BENCH_PARAMS").unwrap_or_default();
    if text.trim().is_empty() {
        return default;
    }
    let body = text.trim().trim_start_matches('{').trim_end_matches('}');
    for pair in body.split(',').filter(|p| !p.trim().is_empty()) {
        let (key, value) = pair.split_once(':').expect("BREP_BENCH_PARAMS: a flat object");
        if key.trim().trim_matches('"') == name {
            return value.trim().parse().expect("BREP_BENCH_PARAMS: a number");
        }
    }
    default
}
