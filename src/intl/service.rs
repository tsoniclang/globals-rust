// ICU4C C ABI. The matching pair of libraries stays loaded for the lifetime
// of every function pointer, including formatter destruction at thread exit.
pub(crate) use crate::intl_icu::NativeIntl;
use libloading::Library;
use std::sync::OnceLock;
pub(crate) use std::{
    ffi::{CStr, CString, c_char, c_void},
    ptr::{null, null_mut},
    rc::Rc,
};
pub(crate) type R<T> = std::io::Result<T>;
pub(crate) type P = *mut c_void;
pub(crate) type S = *mut i32;
pub(crate) type C = *const c_char;
pub(crate) type U = *const u16;
pub(crate) type B = *mut u16;
pub(crate) type A = *mut c_char;
pub(crate) fn bad() -> std::io::Error {
    std::io::Error::other("ERR_INVALID_ARG_VALUE: Invalid internationalization option")
}
pub(crate) fn ok(s: i32) -> R<()> {
    if s > 0 {
        Err(std::io::Error::other(format!(
            "ERR_INVALID_ARG_VALUE: ICU status {s}"
        )))
    } else {
        Ok(())
    }
}
pub(crate) fn c(s: &str) -> R<CString> {
    Ok(CString::new(s)?)
}
pub(crate) fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}
pub(crate) fn string(p: C) -> R<String> {
    if p.is_null() {
        return Err(bad());
    }
    // Private callers pass a live ICU-owned terminated identifier.
    Ok(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}
struct Api(Library, Library, u32);
fn load() -> Option<Api> {
    for n in (74..=99).rev() {
        let path = |name: &str| {
            if cfg!(target_os = "macos") {
                format!("libicu{name}.{n}.dylib")
            } else {
                format!("libicu{name}.so.{n}")
            }
        };
        // Fixed host library names only. Both components must have the same major.
        unsafe {
            if let Ok(a) = Library::new(path("uc"))
                && let Ok(b) = Library::new(path("i18n"))
            {
                return Some(Api(a, b, n));
            }
        }
    }
    None
}
pub(crate) unsafe fn lookup<T: Copy>(name: &str) -> R<T> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    let api = API
        .get_or_init(load)
        .as_ref()
        .ok_or_else(|| std::io::Error::other("ERR_ICU_MISSING: Require ICU 74 or later"))?;
    let key = format!("{name}_{}", api.2);
    // Each invocation gives the matching ICU C signature. The libraries never unload.
    unsafe {
        api.1
            .get::<T>(key.as_bytes())
            .or_else(|_| api.0.get::<T>(key.as_bytes()))
            .map(|v| *v)
            .map_err(std::io::Error::other)
    }
}
macro_rules! call{($name:expr,($($ty:ty),*)->$ret:ty,$($arg:expr),*)=>{{
 // Typed ICU entry. Borrowed buffers and handles live through the synchronous call.
 let f=unsafe{$crate::intl_service::lookup::<unsafe extern "C" fn($($ty),*)->$ret>($name)?};
 unsafe{f($($arg),*)}
}}}
pub(crate) use call;
pub(crate) struct Handle(pub P, unsafe extern "C" fn(P));
impl Handle {
    pub fn new(p: P, s: i32, end: &str) -> R<Self> {
        // The close operation matches the constructor at each call site.
        let close = unsafe { lookup(end)? };
        if p.is_null() {
            return Err(bad());
        }
        let out = Self(p, close);
        ok(s)?;
        Ok(out)
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        // Single owner of the live ICU object.
        unsafe { (self.1)(self.0) }
    }
}
pub(crate) fn wide(mut f: impl FnMut(B, i32, S) -> R<i32>) -> R<String> {
    let mut v = vec![0u16; 128];
    loop {
        let mut s = 0;
        let n = f(v.as_mut_ptr(), v.len() as i32, &mut s)?;
        if s == 15 && n >= v.len() as i32 {
            v.resize(n as usize + 1, 0);
            continue;
        }
        ok(s)?;
        return Ok(String::from_utf16_lossy(
            v.get(..n as usize).ok_or_else(bad)?,
        ));
    }
}
pub(crate) fn text(mut f: impl FnMut(A, i32, S) -> R<i32>) -> R<String> {
    let mut v = vec![0u8; 128];
    loop {
        let mut s = 0;
        let n = f(v.as_mut_ptr().cast(), v.len() as i32, &mut s)?;
        if s == 15 && n >= v.len() as i32 {
            v.resize(n as usize + 1, 0);
            continue;
        }
        ok(s)?;
        return Ok(String::from_utf8_lossy(v.get(..n as usize).ok_or_else(bad)?).into_owned());
    }
}
pub(crate) fn style(s: &str) -> i32 {
    match s {
        "long" => 0,
        "short" => 1,
        _ => 2,
    }
}
