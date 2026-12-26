# globals-rust

The [common contract](https://github.com/tsoniclang/globals-js/blob/main/docs/scope.md) defines the public modules. The Rust package takes its Tsonic sources and native facts from globals-mojo. The form manifest identifies the source revision and the files reused unchanged. The package is under development.

## Responsibilities

Tsonic owns argument validation, overloads, subscriptions and portable algorithms. Rust 1.98.1 edition 2024 provides the native operations on Linux x64 and macOS on Apple silicon. Part 6 of the Rust target design defines the installed crate boundary. Each declaration has an adjacent rules file. The crate root selects native modules by path. Recoverable failures cross the boundary as Result. A handle clone must refer to the same state. Callbacks stay on the program thread.

## Values and events

Portable code owns URI and base64 syntax and the state of text decoders. Rust supplies byte conversion, floating point operations and output. The runtime owns scheduling. Timers and streams must release callbacks on cancellation and completion.
