use tsonic_runtime::{Failure, start};

/// tsonic:loop
pub fn nativeReport(text: &str) {
    start::unhandled(Failure::new(text.into(), "event listener"));
}
