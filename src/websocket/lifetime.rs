use crate::{timers::nativeSetImmediate, timers_handles::NativeTimer};
use tsonic_runtime::Failure;

pub fn launch(callback: impl FnMut() -> Result<(), Failure> + 'static) -> NativeTimer {
    nativeSetImmediate(callback)
}
