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
struct Api(Library, Option<Library>, u32);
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
        {
            if let Ok(a) = unsafe { Library::new(path("uc")) }
                && let Ok(b) = unsafe { Library::new(path("i18n")) }
            {
                return Some(Api(a, Some(b), n));
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        // Apple ships one library with unversioned entry points on most systems.
        let a = unsafe { Library::new("/usr/lib/libicucore.A.dylib") }.ok()?;
        // Probe a stable symbol once to determine the suffix, if any.
        let version = (74..=99)
            .rev()
            .find(|n| unsafe {
                a.get::<unsafe extern "C" fn() -> C>(format!("uloc_getDefault_{n}").as_bytes())
                    .is_ok()
            })
            .unwrap_or(0);
        return Some(Api(a, None, version));
    }
    #[cfg(not(target_os = "macos"))]
    None
}
fn missing() -> std::io::Error {
    #[cfg(target_os = "macos")]
    let help = "Install icu4c with Homebrew and expose its lib directory to the loader";
    #[cfg(not(target_os = "macos"))]
    let help = "Install ICU 74 or later (libicu74 on Ubuntu 24.04)";
    std::io::Error::other(format!("ERR_ICU_MISSING: {help}"))
}
// The caller supplies the exact ABI of this ICU symbol.
pub(crate) unsafe fn lookup<T: Copy>(name: &str) -> R<T> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    let api = API.get_or_init(load).as_ref().ok_or_else(missing)?;
    // The caller specifies the exact C type. The library stays loaded.
    let get = |lib: &Library, key: &str| unsafe { lib.get::<T>(key.as_bytes()) }.map(|v| *v);
    if let Some(b) = &api.1 {
        let key = format!("{name}_{}", api.2);
        get(b, &key)
            .or_else(|_| get(&api.0, &key))
            .map_err(|_| missing())
    } else {
        get(&api.0, name)
            .or_else(|_| get(&api.0, &format!("{name}_{}", api.2)))
            .map_err(|_| missing())
    }
}
macro_rules! call {
    ($name:literal,($($ty:ty),*)->$ret:ty,$($arg:expr),*)=>{{
        static ENTRY:std::sync::OnceLock<unsafe extern "C" fn($($ty),*)->$ret>=std::sync::OnceLock::new();
        // The literal and its ABI are constant at this call site.
        let f=match ENTRY.get(){
            Some(f)=>*f,
            None=>{let f=unsafe{$crate::intl_service::lookup($name)?};*ENTRY.get_or_init(||f)}
        };
        // Arguments remain live through this synchronous call.
        unsafe{f($($arg),*)}
    }};
    ($name:expr,($($ty:ty),*)->$ret:ty,$($arg:expr),*)=>{{
 // Typed ICU entry. Borrowed buffers and handles live through the synchronous call.
 let f=unsafe{$crate::intl_service::lookup::<unsafe extern "C" fn($($ty),*)->$ret>($name)?};
 unsafe{f($($arg),*)}
}}}
pub(crate) use call;
type Close = unsafe extern "C" fn(P);
pub(crate) trait Kind {
    fn close() -> R<Close>;
}
pub(crate) trait Formatted: Kind {
    const PREFIX: &'static str;
}
macro_rules! owner {
    ($kind:ident,$end:literal) => {
        pub(crate) enum $kind {}
        impl Kind for $kind {
            fn close() -> R<Close> {
                static CLOSE: OnceLock<Close> = OnceLock::new();
                if let Some(f) = CLOSE.get() {
                    return Ok(*f);
                }
                // Every ICU destructor below accepts just the owned object.
                let f = unsafe { lookup($end)? };
                Ok(*CLOSE.get_or_init(|| f))
            }
        }
    };
}
owner!(Collator, "ucol_close");
owner!(DisplayNames, "uldn_close");
owner!(Patterns, "udatpg_close");
owner!(Relative, "ureldatefmt_close");
owner!(DateFormat, "udat_close");
owner!(DateRange, "udtitvfmt_close");
owner!(Positions, "ufieldpositer_close");
owner!(Resource, "ures_close");
owner!(PluralRules, "uplrules_close");
owner!(Enumeration, "uenum_close");
owner!(NumberSystem, "unumsys_close");
owner!(Locale, "ulocale_close");
owner!(NumberFormat, "unumf_close");
owner!(RangeFormat, "unumrf_close");
owner!(Breaks, "ubrk_close");
owner!(ListFormat, "ulistfmt_close");
owner!(Position, "ucfpos_close");
owner!(LocaleBuilder, "ulocbld_close");
owner!(SingleValue, "unumf_closeResult");
impl Formatted for SingleValue {
    const PREFIX: &'static str = "unumf";
}
owner!(RangeValue, "unumrf_closeResult");
impl Formatted for RangeValue {
    const PREFIX: &'static str = "unumrf";
}
owner!(DateValue, "udtitvfmt_closeResult");
impl Formatted for DateValue {
    const PREFIX: &'static str = "udtitvfmt";
}
owner!(ListValue, "ulistfmt_closeResult");
impl Formatted for ListValue {
    const PREFIX: &'static str = "ulistfmt";
}
owner!(RelativeValue, "ureldatefmt_closeResult");
impl Formatted for RelativeValue {
    const PREFIX: &'static str = "ureldatefmt";
}

pub(crate) struct Handle<K>(std::ptr::NonNull<K>, Close);
impl<K: Kind> Handle<K> {
    pub fn ptr(&self) -> P {
        self.0.as_ptr().cast()
    }
    pub fn open(make: impl FnOnce() -> R<(P, i32)>) -> R<Self> {
        // Bind the destructor before acquiring a handle, even on partial installations.
        let close = K::close()?;
        let (raw, status) = make()?;
        let owner = Self(std::ptr::NonNull::new(raw.cast()).ok_or_else(bad)?, close);
        ok(status)?;
        Ok(owner)
    }
}
impl<K> Drop for Handle<K> {
    fn drop(&mut self) {
        // Each kind supplies its own destructor, including on a failed status.
        unsafe { (self.1)(self.0.as_ptr().cast()) }
    }
}
pub(crate) fn length(n: usize) -> R<i32> {
    i32::try_from(n).map_err(|_| bad())
}
// ICU may return a size or a warning even when a request writes no
// output. Keep the short scratch buffer on the stack and expose only
// the checked prefix. Retry with room for a terminator on overflow.
fn output<T: Copy + Default>(
    mut fill: impl FnMut(*mut T, i32, &mut i32) -> R<i32>,
    decode: impl Fn(&[T]) -> String,
) -> R<String> {
    let mut local = [T::default(); 128];
    let mut large = Vec::new();
    loop {
        let v: &mut [T] = if large.is_empty() {
            &mut local
        } else {
            &mut large
        };
        let capacity = length(v.len())?;
        let mut status = 0;
        let n = fill(v.as_mut_ptr(), capacity, &mut status)?;
        if status == 15 && n >= capacity {
            let needed = n.checked_add(1).ok_or_else(bad)?;
            large.resize(needed as usize, T::default());
            continue;
        }
        ok(status)?;
        return Ok(decode(v.get(..n as usize).ok_or_else(bad)?));
    }
}
pub(crate) fn wide(f: impl FnMut(B, i32, &mut i32) -> R<i32>) -> R<String> {
    output(f, String::from_utf16_lossy)
}
pub(crate) fn text(mut f: impl FnMut(A, i32, &mut i32) -> R<i32>) -> R<String> {
    output(
        |p: *mut u8, n, s| f(p.cast(), n, s),
        |v| String::from_utf8_lossy(v).into_owned(),
    )
}
#[test]
fn invalid_icu_extent_is_rejected() {
    assert!(wide(|_, _, _| Ok(-1)).is_err());
    assert!(text(|_, cap, _| Ok(cap + 1)).is_err());
    assert!(
        wide(|_, _, s| {
            *s = 15;
            Ok(i32::MAX)
        })
        .is_err()
    );
}
pub(crate) fn style(s: &str) -> i32 {
    match s {
        "long" => 0,
        "short" => 1,
        _ => 2,
    }
}

#[test]
fn handle_needs_close_and_releases_failed_open() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static RELEASED: AtomicUsize = AtomicUsize::new(0);
    enum Missing {}
    impl Kind for Missing {
        fn close() -> R<Close> {
            Err(missing())
        }
    }
    assert!(Handle::<Missing>::open(|| panic!("opened before binding close")).is_err());

    enum Present {}
    extern "C" fn release(_: P) {
        RELEASED.fetch_add(1, Ordering::Relaxed);
    }
    impl Kind for Present {
        fn close() -> R<Close> {
            Ok(release)
        }
    }
    let mut slot = 0u8;
    assert!(Handle::<Present>::open(|| Ok((std::ptr::from_mut(&mut slot).cast(), 1))).is_err());
    assert_eq!(RELEASED.load(Ordering::Relaxed), 1);
}
