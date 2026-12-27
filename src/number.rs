pub fn nativeParseInteger(text: &str) -> Option<i64> {
    nativeParseRadix(text, 10)
}
pub fn nativeParseRadix(text: &str, radix: i32) -> Option<i64> {
    if !(2..=36).contains(&radix) {
        return None;
    }
    i64::from_str_radix(text.trim(), radix as u32).ok()
}
pub fn nativeParseFloat(text: &str) -> Option<f64> {
    let input = text.trim();
    match input {
        "Infinity" | "+Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        _ if input
            .bytes()
            .any(|b| b.is_ascii_alphabetic() && !matches!(b, b'e' | b'E')) =>
        {
            None
        }
        _ => input.parse().ok(),
    }
}
pub fn nativeIsFinite(value: f64) -> bool {
    value.is_finite()
}
pub fn nativeIsNaN(value: f64) -> bool {
    value.is_nan()
}
