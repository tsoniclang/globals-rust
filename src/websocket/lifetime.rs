use crate::timers_handles::NativeTimer;
use tsonic_runtime::Failure;

pub fn launch(callback: impl FnMut() -> Result<(), Failure> + 'static) -> NativeTimer {
    NativeTimer::activity(tsonic_runtime::wait::program_activity(callback))
}
