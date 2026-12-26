use crate::timers_handles::NativeTimer;
use tsonic_runtime::Failure;
pub fn nativeSetTimeout(
    callback: impl FnMut() -> Result<(), Failure> + 'static,
    milliseconds: u32,
) -> NativeTimer {
    NativeTimer::schedule(callback, milliseconds, false)
}
pub fn nativeSetInterval(
    callback: impl FnMut() -> Result<(), Failure> + 'static,
    milliseconds: u32,
) -> NativeTimer {
    NativeTimer::schedule(callback, milliseconds, true)
}
pub fn nativeSetImmediate(callback: impl FnMut() -> Result<(), Failure> + 'static) -> NativeTimer {
    NativeTimer::schedule(callback, 0, false)
}
pub fn nativeQueueMicrotask(callback: impl FnMut() -> Result<(), Failure> + 'static) {
    nativeSetImmediate(callback);
}
pub fn nativeCancel(timer: &NativeTimer) {
    timer.cancel()
}
pub fn nativeRefresh(timer: &NativeTimer) {
    timer.refresh()
}
pub fn nativeHasRef(timer: &NativeTimer) -> bool {
    timer.has_ref()
}
pub fn nativeRef(timer: &NativeTimer) {
    timer.set_ref(true)
}
pub fn nativeUnref(timer: &NativeTimer) {
    timer.set_ref(false)
}
pub fn nativeCancelled(timer: &NativeTimer) -> bool {
    timer.cancelled()
}
