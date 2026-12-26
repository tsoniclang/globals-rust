use tsonic_runtime::{Failure, wait};
/// tsonic:loop
pub fn nativeReport(text: &str) {
    let message = text.to_owned();
    wait::program_timer(std::time::Duration::ZERO, move || {
        Err(Failure::new(message.as_str().into(), "event listener"))
    });
}
