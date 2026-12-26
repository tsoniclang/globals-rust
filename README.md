# @tsonic/globals-rust

This package supplies js: modules for Tsonic programs compiled to Rust. Import individual modules such as `js:text` and `js:base64`. Build with Rust 1.98.1 on Linux x64 or macOS on Apple silicon.

## Numeric differences from JavaScript

| Operation | Rust behavior |
| --- | --- |
| `js:number` · `parseInt` | The whole trimmed input must fit a signed 64-bit integer. The default radix is 10. An invalid radix, trailing text, a prefix such as `0x` or overflow returns `null`. |
| `js:number` · `parseFloat` | The whole trimmed input must be a floating-point value. An incomplete exponent such as `1e+` returns `null`. The spellings `Infinity`, `+Infinity` and `-Infinity` are accepted. |
| `js:math` · `Math.pow` | Rust uses `f64::powf`. The host determines exceptional results, including `pow(-1, Infinity)` and `pow(1, NaN)`. |
