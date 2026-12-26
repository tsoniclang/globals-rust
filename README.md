# @tsonic/globals-rust

This package supplies `js:` modules for Tsonic programs compiled to Rust. Import individual modules such as `js:text` and `js:base64`. Use Rust 1.98.1 or later and edition 2024 on Linux x64 or macOS on Apple silicon.

Start in a [Rust application](https://github.com/tsoniclang/tsonic/blob/main/docs/handbook/rust/build.md) with the runtime crate
from `@tsonic/rust`. Keep the `js:globals` import when switching targets. Install the
[matching package for JavaScript, Mojo, C# or Rust](https://github.com/tsoniclang/tsonic/blob/main/docs/handbook/modules/packages.md#match-the-import-to-the-package)
for Tsonic 0.3.0.

```sh
npm install @tsonic/globals-rust
cargo add --path node_modules/@tsonic/globals-rust
cargo fetch
```

Some imports require [Cargo features](https://github.com/tsoniclang/tsonic/blob/main/docs/handbook/rust/libraries.md#enable-the-features-you-use).
For `js:fetch`, add `--features fetch` to the `cargo add` command.

| Import | Cargo feature | Native dependencies |
| --- | --- | --- |
| `js:url`, or `URL` and `URLSearchParams` from `js:globals` | url | idna |
| js:intl | intl | libloading and host ICU |
| `js:crypto`, or `crypto` from `js:globals` | crypto | OpenSSL and zeroize |
| `js:streams` for compression, or `CompressionStream` and `DecompressionStream` from `js:globals` | compression | libz-sys and brotli-decompressor |
| `js:fetch`, or `fetch`, `Request`, `Response`, `Blob` and `File` from `js:globals` | fetch | idna, socket2, OpenSSL, crypto and compression |
| `js:websocket`, or `WebSocket` from `js:globals` | websocket | idna, socket2, OpenSSL and crypto |

Fetch and WebSocket include the URL feature. Intl loads the host ICU libraries independently of URL processing.

For a source checkout, place the Rust backend at `../rust` so Cargo resolves
`../rust/runtime`.

## Numeric differences from JavaScript

| Operation | Rust behavior |
| --- | --- |
| `js:number` · `parseInt` | The whole trimmed input must fit a signed 64-bit integer. The default radix is 10. An invalid radix, trailing text, a prefix such as `0x` or overflow returns `null`. |
| `js:number` · `parseFloat` | The whole trimmed input must be a floating-point value. An incomplete exponent such as `1e+` returns `null`. The spellings `Infinity`, `+Infinity` and `-Infinity` are accepted. |
| `js:math` · `Math.pow` | Rust uses `f64::powf`. The host determines exceptional results, including `pow(-1, Infinity)` and `pow(1, NaN)`. |

## Host requirements

Install Rust 1.98.1 and a C toolchain. On Ubuntu 24.04 use `build-essential`.
On Apple silicon use the Xcode Command Line Tools.

Cargo enables no optional features by default. Fetch and WebSocket use
`socket2` and OpenSSL for client connections and enable crypto. This
package exposes no TLS server API. Crypto also works independently with
OpenSSL. Fetch enables compression through Brotli and `libz-sys`, which
selects a system or bundled zlib. Include notices for the dependencies
linked into the application. This npm package ships no copies of those
libraries.

| Library | Ubuntu 24.04 | macOS on Apple silicon |
| --- | --- | --- |
| OpenSSL 3 for TLS and cryptography | Install `libssl-dev` and `pkg-config` | Install `openssl@3` with Homebrew |
| ICU for `js:intl` | Install `libicu74` | macOS 27.3.1 provides the required symbols. On systems with missing symbols install `icu4c` with Homebrew and expose its lib directory to the loader. |
| zlib and Brotli | No additional package | No additional package |

To build OpenSSL from source instead, enable the `vendored` feature of the `openssl` crate in the application’s Cargo manifest.
