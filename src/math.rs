pub fn nativeAbs(x: f64) -> f64 {
    x.abs()
}
pub fn nativeCeil(x: f64) -> f64 {
    x.ceil()
}
pub fn nativeFloor(x: f64) -> f64 {
    x.floor()
}
pub fn nativeTrunc(x: f64) -> f64 {
    x.trunc()
}
pub fn nativeSqrt(x: f64) -> f64 {
    x.sqrt()
}
pub fn nativeCbrt(x: f64) -> f64 {
    x.cbrt()
}
pub fn nativeExp(x: f64) -> f64 {
    x.exp()
}
pub fn nativeLog(x: f64) -> f64 {
    x.ln()
}
pub fn nativeLog2(x: f64) -> f64 {
    x.log2()
}
pub fn nativeLog10(x: f64) -> f64 {
    x.log10()
}
pub fn nativeSin(x: f64) -> f64 {
    x.sin()
}
pub fn nativeCos(x: f64) -> f64 {
    x.cos()
}
pub fn nativeTan(x: f64) -> f64 {
    x.tan()
}
pub fn nativeAsin(x: f64) -> f64 {
    x.asin()
}
pub fn nativeAcos(x: f64) -> f64 {
    x.acos()
}
pub fn nativeAtan(x: f64) -> f64 {
    x.atan()
}
pub fn nativeSinh(x: f64) -> f64 {
    x.sinh()
}
pub fn nativeCosh(x: f64) -> f64 {
    x.cosh()
}
pub fn nativeTanh(x: f64) -> f64 {
    x.tanh()
}
pub fn nativeAcosh(x: f64) -> f64 {
    x.acosh()
}
pub fn nativeAsinh(x: f64) -> f64 {
    x.asinh()
}
pub fn nativeAtanh(x: f64) -> f64 {
    x.atanh()
}
pub fn nativeExpm1(x: f64) -> f64 {
    x.exp_m1()
}
pub fn nativeLog1p(x: f64) -> f64 {
    x.ln_1p()
}
pub fn nativeRound(x: f64) -> f64 {
    let low = x.floor();
    if x - low >= 0.5 { x.ceil() } else { low }
}
pub fn nativeSign(x: f64) -> f64 {
    if x == 0.0 { x } else { x.signum() }
}
pub fn nativeHypot(values: &[f64]) -> f64 {
    values.iter().copied().fold(0., f64::hypot)
}
pub fn nativeMin(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::INFINITY, |a, b| {
        if b.is_nan() || b < a || (a == b && b.is_sign_negative()) {
            b
        } else {
            a
        }
    })
}
pub fn nativeMax(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::NEG_INFINITY, |a, b| {
        if b.is_nan() || b > a || (a == b && b.is_sign_positive()) {
            b
        } else {
            a
        }
    })
}
pub fn nativeAtan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}
pub fn nativePow(x: f64, y: f64) -> f64 {
    if x.abs() == 1.0 && !y.is_finite() {
        f64::NAN
    } else {
        x.powf(y)
    }
}
pub fn nativeClz32(x: i32) -> i32 {
    x.leading_zeros() as i32
}
pub fn nativeImul(x: i32, y: i32) -> i32 {
    x.wrapping_mul(y)
}
pub fn nativeFround(x: f64) -> f64 {
    x as f32 as f64
}
pub fn nativeRandom() -> f64 {
    use std::hash::{BuildHasher, RandomState};
    thread_local! {static RNG:(RandomState,std::cell::Cell<u64>)=Default::default();}
    RNG.with(|(seed, counter)| {
        let n = counter.get();
        counter.set(n.wrapping_add(1));
        (seed.hash_one(n) >> 11) as f64 / 9007199254740992.0
    })
}
