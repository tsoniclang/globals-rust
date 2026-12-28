# globals-rust

## Rules for the native source transition

Use one source in ets for runtime and library operations with the same
contract. Compile it to each target and use the target's own operations
where they meet the contract. Share a Rust host operation only after
individual approval when the target lacks it. Exclude TLS transport.
Keep plain HTTP and reject a secure transport before connecting, including
after a redirect. The error is `ERR_TLS_UNAVAILABLE: TLS is not part of the library`.

Descriptions of existing handwritten providers below record the migration
baseline. They grant no approval for additional native code. Retire these
providers as their checked replacements pass behavior and cost comparisons.
Only project code and target-owner dependencies are admissible. Review
indirect dependencies individually. No new C implementation or binding is
permitted. Every handwritten C#, Rust or Mojo file and function needs
explicit core approval, including tests.

The [common contract](https://github.com/tsoniclang/globals-js/blob/main/docs/scope.md) defines the public modules. The Rust package takes its Tsonic sources and native facts from globals-mojo. The form manifest identifies the source revision and the files reused unchanged. The package is under development.

## Responsibilities

Tsonic owns argument validation, overloads, subscriptions and portable algorithms. Rust 1.98.1 edition 2024 provides the native operations on Linux x64 and macOS on Apple silicon. Part 6 of the Rust target design defines the installed crate boundary. Each declaration has an adjacent rules file. The crate root selects native modules by path. Recoverable failures cross the boundary as Result. A handle clone must refer to the same state. Callbacks stay on the program thread.

## Values and events

Portable code owns URI and base64 syntax and the state of text decoders. Borrowed string slices use runtime Text elements. Rust supplies byte conversion, floating point operations and output. Console traces retain the native frames and locations, with the shared four-space `at ` prefix on each frame. The runtime owns scheduling. Timers and streams must release callbacks on cancellation and completion.

## Asynchronous operations

Listener failures enter the runtime’s unhandled error queue. The loop drains that queue even when the entry function has returned. The runtime schedules program timers. A timer alone never extends the life of a program. The reference flag is observable through the handle. Immediate calls and microtasks request zero delay. A signal retains one wake until its waiter polls. Event timestamps use the same monotonic clock as performance entries. Each observer owns its undelivered entries and schedules at most one delivery at a time.

## Stream codecs

The stream pulls at most 64 KiB per native call. Rust retains the input until consumed. libz-sys (MIT or Apache-2.0) links zlib on the host or builds its included copy. The zlib library (zlib licence) supplies raw DEFLATE, zlib and gzip on Linux and macOS. Only HTTP decoding admits multiple gzip members. Brotli decoding uses brotli-decompressor (BSD-3-Clause or MIT), with alloc-stdlib and alloc-no-stdlib (BSD-3-Clause). Rust std provides no codec for these formats.

## URLs

The pinned Tsonic parser owns URL syntax. The host converter uses the idna crate (MIT or Apache-2.0) for nontransitional UTS 46 processing without DNS length checks.

The idna adapter uses ICU4X data and libraries under Unicode-3.0. Only the url feature includes this converter. The shared ICU handle retains per-thread identity independently of URL support. Fetch and WebSocket both parse URLs and select url. Intl uses the host ICU libraries through libloading and does not need IDNA.

## Network

socket2 (MIT or Apache-2.0) supplies nonblocking sockets. The runtime owns descriptor waits and deadlines. A socket interrupts pending registrations before close. Address lookup runs on the runtime pool. The openssl and openssl-sys crates (Apache-2.0 or MIT) use the host OpenSSL 3 library (Apache-2.0). OpenSSL owns TLS, certificate checks and negotiation. Tsonic owns connection policy, HTTP framing and backpressure. HTTP body decoding uses the stream codecs.

The OpenSSL bridge uses foreign-types and foreign-types-shared (MIT or Apache-2.0) to borrow handles for OpenSSL controls.

A server sets its OpenSSL session ID context before the first handshake. The context is SHA-256 over the request and strict flags (one byte each), then the DER client authorities in configuration order. Servers sharing ticket keys can resume only under the same client authentication policy. ClientHello selection installs the selected context before OpenSSL processes resumption.

## Fetch and WebSocket

Fetch uses the network engine and a per-program idle pool with a four-second expiry, eight idle connections per origin and 64 in total. The loop clears it at shutdown. A Blob is a view over immutable bytes. Slicing shares the allocation and reading copies only the visible range. The Tsonic layer normalizes bounds and media types and checks integrity. OpenSSL digests run on the runtime worker pool.

WebSocket reuses the same connection and TLS code. OpenSSL provides random bytes for the nonce and masks. The Tsonic transport owns message validation and ordering. A native frame write allocates once for its header, mask and masked bytes. The runtime launches a WebSocket activity on the next timer turn and holds its task until socket cancellation or loop shutdown.

## Cargo features

The default set is empty. Enable the corresponding feature in the consuming Cargo.toml. The Rust reader checks reached native modules against Cargo metadata. The Tsonic manifest supplies the import namespace and internal module list.

| Import | Cargo feature | Native dependencies |
| --- | --- | --- |
| js:url | url | idna |
| js:intl | intl | libloading and host ICU |
| js:crypto | crypto | OpenSSL and zeroize |
| js:streams compression operations | compression | libz-sys and brotli-decompressor |
| js:fetch | fetch | idna, socket2, OpenSSL, crypto and compression |
| js:websocket | websocket | idna, socket2, OpenSSL and crypto |

## Web Crypto

The crypto feature uses OpenSSL for key generation, key checks, derivation, signing, verification and encryption. The Tsonic layer validates usage and extractability. Each handle shares an immutable description and an OpenSSL key or zeroizing byte allocation. OpenSSL frees private keys. zeroize (MIT or Apache-2.0) clears owned secret buffers on release. Verification uses OpenSSL or its constant-time comparison. AES-KW uses the OpenSSL wrap ciphers without padding. Cipher failures report ERR_INVALID_ARG_VALUE. Work runs on the runtime pool.

## Date

The shared calendar retains the Mojo gap and fold rules. Rust reads SystemTime and uses the host reentrant calendar functions for offsets and zone labels. Formatting uses fixed English weekday and month names.

## Intl

The intl feature opens matching ICU4C common and internationalization libraries from major 99 down to 74. The rust_icu_sys bindings omit number ranges, relative date results, locale builders and field positions, so libloading (ISC) resolves the versioned C interface as in Mojo. One process-wide pair keeps every formatter's release function live. Rust owns UTF-16 conversion buffers. Break offsets and formatted field offsets count UTF-16 units.
Fixed ICU entry points are cached per call site. On macOS the system libicucore is the fallback when the versioned pair is absent.

Socket calls classify transient errors before converting failures to
symbolic host codes. A filesystem Unix listener retains the containing
directory and verifies the socket type, device and inode at close.

### Clone and globals

The public clone helper uses the language copy operation on Copyable
values. The globals module only re-exports the portable modules.
Neither needs a native entry.

On Darwin an AF_UNSPEC disconnect that reports a family or argument
error succeeds only when the peer query confirms ENOTCONN. IPv4 multicast
TTL and loopback use the byte arguments specified by Darwin ip(4).

## Shared signatures

The Date constructors and UTC, unwrapKey, and the constructors in the crypto model and Intl options keep their portable argument lists, including those with more than five inputs. An internal reduction belongs in the shared source so every target exposes the same contract.

## Rust native boundaries

A typed owner releases each acquired resource in Drop. Borrow inputs for
the call and publish only the initialized output covered by its status
and returned length. A callback borrows its registered context until it
returns and contains panics at the ABI boundary. Use safe Rust between
individual foreign calls and pointer accesses. Keep an unsafe caller
contract only when the caller must establish a storage or lifetime fact.

Use rustix for system calls with the same flags, errors and ownership.
A foreign function is safe to call when its declared types prove all its
preconditions. An opaque object that the library updates through a shared
reference has interior mutability. Callbacks borrow state only for the call.
