use std::time::SystemTime;
pub fn nativeNow() -> i64 {
    match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => d.as_millis() as i64,
        Err(e) => -(e.duration().as_nanos().div_ceil(1000000) as i64),
    }
}
fn parts(s: i64, utc: bool) -> libc::tm {
    let mut t = std::mem::MaybeUninit::uninit();
    // A non-null return initializes this exact record for the given second.
    let out = if utc {
        unsafe { libc::gmtime_r(&s, t.as_mut_ptr()) }
    } else {
        unsafe { libc::localtime_r(&s, t.as_mut_ptr()) }
    };
    if out.is_null() {
        // Preserve the zero offset fallback outside the host calendar range.
        return unsafe { std::mem::zeroed() };
    }
    unsafe { t.assume_init() }
}
fn offset(s: i64) -> i64 {
    parts(s, false).tm_gmtoff
}
pub fn nativeLocalOffset(ms: i64) -> i32 {
    offset(ms.div_euclid(1000)) as i32
}
pub fn nativeLocalInstant(ms: i64) -> i64 {
    let s = ms.div_euclid(1000);
    let before = offset(s - 172800);
    let after = offset(s + 172800);
    let shift = if before != after && offset(s - before) != before && offset(s - after) == after {
        after
    } else {
        before
    };
    ms - shift * 1000
}
fn date(t: &libc::tm, utc: bool) -> String {
    let day = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.tm_wday as usize];
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][t.tm_mon as usize];
    let year = t.tm_year + 1900;
    let sign = if year < 0 { "-" } else { "" };
    let year = year.abs();
    let d = t.tm_mday;
    if utc {
        format!("{day}, {d:02} {month} {sign}{year:04}")
    } else {
        format!("{day} {month} {d:02} {sign}{year:04}")
    }
}
fn clock(t: &libc::tm) -> String {
    format!("{:02}:{:02}:{:02}", t.tm_hour, t.tm_min, t.tm_sec)
}
fn local(t: &libc::tm) -> String {
    let mut b = [0u8; 64];
    // The host reads this tm and the static format, with output bounded by b.
    let n = unsafe { libc::strftime(b.as_mut_ptr().cast(), b.len(), c"%Z".as_ptr(), t) };
    let zone = String::from_utf8_lossy(&b[..n]);
    let sign = if t.tm_gmtoff < 0 { '-' } else { '+' };
    let m = t.tm_gmtoff.abs() / 60;
    format!("{} GMT{sign}{:02}{:02} ({zone})", clock(t), m / 60, m % 60)
}
pub fn nativeToUTCString(ms: i64) -> String {
    let t = parts(ms.div_euclid(1000), true);
    format!("{} {} GMT", date(&t, true), clock(&t))
}
pub fn nativeToString(ms: i64) -> String {
    let t = parts(ms.div_euclid(1000), false);
    format!("{} {}", date(&t, false), local(&t))
}
pub fn nativeToDateString(ms: i64) -> String {
    date(&parts(ms.div_euclid(1000), false), false)
}
pub fn nativeToTimeString(ms: i64) -> String {
    local(&parts(ms.div_euclid(1000), false))
}
