// libloading 0.9 and the host ICU4C, as for js:intl.
use libloading::Library;
use std::{
    ffi::{c_char, c_void},
    fs,
    time::Instant,
};

type Handle = *mut c_void;
type Status = *mut i32;
type Open = unsafe extern "C" fn(*const u16, i32, *const c_char, Status) -> Handle;
type ResultOpen = unsafe extern "C" fn(Status) -> Handle;
type Format = unsafe extern "C" fn(Handle, f64, Handle, Status);
type Text = unsafe extern "C" fn(Handle, *mut u16, i32, Status) -> i32;
type Close = unsafe extern "C" fn(Handle);

fn library() -> (Library, String) {
    for v in (74..=99).rev() {
        let path = if cfg!(target_os = "macos") {
            format!("libicui18n.{v}.dylib")
        } else {
            format!("libicui18n.so.{v}")
        };
        // Only the versioned host ICU is used. Symbols stay within its lifetime.
        if let Ok(lib) = unsafe { Library::new(path) } {
            return (lib, format!("_{v}"));
        }
    }
    #[cfg(target_os = "macos")]
    // Apple's system library also exports unversioned ICU symbols.
    if let Ok(lib) = unsafe { Library::new("/usr/lib/libicucore.A.dylib") } {
        return (lib, String::new());
    }
    panic!("Missing ICU4C");
}

fn numbers() -> (u128, usize) {
    let (lib, suffix) = library();
    let symbol = |name: &str| format!("unumf_{name}{suffix}");
    let mut status = 0;
    let mut total = 0;
    // The signatures match ICU's unumberformatter.h. All strings and buffers
    // live through each call. Both handles are closed before unloading ICU.
    unsafe {
        let open = lib
            .get::<Open>(symbol("openForSkeletonAndLocale").as_bytes())
            .unwrap();
        let result = lib
            .get::<ResultOpen>(symbol("openResult").as_bytes())
            .unwrap();
        let format = lib
            .get::<Format>(symbol("formatDouble").as_bytes())
            .unwrap();
        let text = lib
            .get::<Text>(symbol("resultToString").as_bytes())
            .unwrap();
        let close = lib.get::<Close>(symbol("close").as_bytes()).unwrap();
        let release = lib.get::<Close>(symbol("closeResult").as_bytes()).unwrap();
        let formatter = open([0u16].as_ptr(), 0, c"en-US".as_ptr(), &mut status);
        let output = result(&mut status);
        assert!(status <= 0 && !formatter.is_null() && !output.is_null());
        let start = Instant::now();
        for i in 0..20000 {
            let mut buf = [0u16; 64];
            status = 0;
            format(formatter, i as f64 + 0.25, output, &mut status);
            assert!(status <= 0);
            let n = text(output, buf.as_mut_ptr(), buf.len() as i32, &mut status);
            assert!(status <= 0);
            let value = String::from_utf16(&buf[..n as usize]).unwrap();
            if i == 1234 {
                assert_eq!(value, "1,234.25");
            }
            total += value.len();
        }
        let elapsed = start.elapsed().as_nanos();
        release(output);
        close(formatter);
        (elapsed, total)
    }
}

pub fn bench(name: &str) -> (u128, usize) {
    if name == "intl" {
        return numbers();
    }
    let data = fs::read("unicode").unwrap();
    let text = fs::read_to_string("unicode").unwrap();
    let mut total = 0;
    let start = Instant::now();
    match name {
        "encode" => {
            for i in 0..1000 {
                let bytes = text.as_bytes().to_vec();
                assert_eq!(bytes.len(), data.len());
                assert_eq!(bytes[i], data[i]);
                total += bytes.len();
            }
        }
        "decode" => {
            for _ in 0..1000 {
                assert_eq!(std::str::from_utf8(&data).unwrap().to_owned(), text);
                total += 1;
            }
        }
        _ => panic!("unknown web case"),
    }
    (start.elapsed().as_nanos(), total)
}
