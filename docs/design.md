# Low-level design of js: on Rust

[High-level design](HLD.md) · [Public contract](https://github.com/tsoniclang/globals-js/blob/main/docs/scope.md)

## 1. Rules

The js: contract determines the import names, signatures, observable errors
and order of effects. The portable Tsonic source makes the decisions a
second target would also have to make. Rust provides the host operations.
The Rust target's library boundary (part 6) translates the checked argument,
result, callback and failure modes. The package cannot infer a weaker mode
from the native signature.

Support Linux x64 and macOS on Apple silicon with Rust 1.98.1, edition
2024. A project that uses only portable operations needs no network,
crypto, ICU or codec dependency. Enable features for reached native
operations as specified in [Cargo features](HLD.md#cargo-features).

## 2. Module map

Each row names the public file `src/<module>.ts`. Files below the
corresponding directory are private. The exception is a public file that
explicitly re-exports declarations from a private file. That exports the
names through the public file only. Paths in the last column are relative
to `src/`; Rust files have the suffix `.rs`.

| Module | Portable responsibility | Platform operation or dependency |
| --- | --- | --- |
| number | Numeric conversion contract, predicates and radix rules | `number` implements scalar operations |
| math | Constants, overloads and argument order | `math` uses floating-point operations with the specified NaN and signed-zero results |
| text | Encoding, incremental decoding, incomplete input and flush | `text/join` builds the output from visible byte ranges |
| base64 | Latin-1 range, alphabet, padding and syntax | `text/base64` converts bytes and text |
| uri | Component and whole-URI escapes and validation | Uses text conversion |
| clone | Require the language copy ability | Language copy operation |
| console | Formatting, groups and timer labels | `console` writes the selected stream and captures native frames |
| date | Calendar arithmetic, clipping, gap and fold selection and English spelling | `date` reads system time, offsets and zone labels |
| intl | Options, locale resolution and public parts | `intl/` calls host ICU through the service owners in §5 |
| url | Parse, serialize and keep search parameters live across replacement | `url/host` converts domain labels |
| crypto | Algorithm normalization, key usage, format and extractability checks | `crypto/` calls OpenSSL on the runtime pool |
| timers | Scheduling interface, cancellation and reference state | `timers` and `timers/handles` use the program scheduler |
| abort | Reason, timeout and linked signal subscriptions | Uses timers and private subscription handles |
| events | Dispatch order, listener removal and subscriptions | `events/wake` signals tasks, `subscriptions/report` queues uncaught listener failures |
| performance | Timeline, entry order, observation and delivery | `performance/clock` reads the monotonic clock also used for event time |
| streams | Queue, demand, cancellation, tee, pipe, finish and error propagation | `streams/compression` and `streams/brotli` own incremental codec state |
| fetch | URL, request, response, redirect, body, integrity and HTTP policy | `fetch/blob`, `fetch/pool` and private network services |
| websocket | Opening, message order, control frames and shutdown | `websocket/frames`, `websocket/lifetime` and private network services |
| globals | Re-export public declarations | No additional platform entry |

### Structure check

The `name` and `internal` lists in [tsonic.json](../tsonic.json) delimit
the package. Only the public roots above may be imported directly.
`src/native.rs` is the crate root. It assigns Rust module names to files
and gates optional operations. `src/system`, `src/subscriptions` and
`src/network` supply private operations to the public rows. They acquire
no separate js: identity. Match an external declaration to its adjacent
`.rules.json`, implementation and Cargo feature. Reject a missing link,
an incompatible mode or an unavailable reached feature before running.

### Fixed inputs

Retain all public Date constructors and UTC, SubtleCrypto.unwrapKey,
CryptoKeyAlgorithm and Intl resolved-option constructors with their
contract arities. Package internal state in a typed record where inputs
form one operation. Changes to portable signatures belong at their common
source.

## 3. Shared sources

[form.json](../form.json) names one globals-mojo revision and each file
taken from it. Compare listed files byte for byte against that revision.
Review a change of origin together with the public contract, the adjacent
native facts and tests. Reuse the common clients in globals-js. Platform
bindings cannot substitute a second parser for URL, HTTP or the calendar.

## 4. Shared platform operations

### Values, errors and clocks

Pass text through runtime Text elements. Keep a borrowed slice within
the call and use its visible length. For a native output buffer, check
the status and returned length before exposing the initialized elements.
Retain native trace locations with four spaces and `at ` before each frame.
Read Date against SystemTime, using reentrant calendar functions. Elapsed
measurements and deadlines use the monotonic clock.

Recoverable errors return Result. Classify would-block and interrupted
operations before translating a terminal error to the symbolic host code.
Use `system/errno` for shared system errors. An error from a scheduled
listener goes to the program's unhandled queue, including after main
returns. Preserve the original result or failure until the language
cleanup decision transfers or replaces it.

### Waiting and cancellation

The program loop owns timers and descriptor registrations. Immediate
calls and microtasks request zero delay. The timer handle exposes its
reference flag. A timer alone never keeps the program alive. Cancel the
scheduled delivery and release the callback when cancelled. On normal
completion release the callback after its last invocation. A wake before
a poll leaves one pending signal. An observer owns undelivered entries
and at most one scheduled delivery. Worker operations return owned
results to the program loop before calling user code.

### Shared network operations

`network/address` performs lookup on the worker pool. `network/socket`
uses socket2 and system calls for nonblocking descriptors. On would-block,
register for the required readiness with the runtime and resume the same
operation on wake. Cancel outstanding registrations before close. Use
rustix with matching ownership, flags and error semantics where available.
A filesystem listener retains the parent directory and checks the socket
type, device and inode before unlinking its own socket. Apply the Darwin
disconnect and multicast argument rules of the HLD.

`network/context` configures trust, certificates and client authentication.
`network/tls` drives OpenSSL 3 handshake, read, write and close through the
same waits, allowing a read to need write readiness and conversely.
Select the server context before resumption. Set its session ID context
before handshake from the two policy bytes and ordered DER authorities as
specified in the HLD. `network/framing` supplies framing primitives.
`network/pool` supplies connection storage. The protocol owner decides
whether a connection may be reused.

## 5. Native files

### Native service lifetime

- **Intl.** `intl/icu` keeps the per-thread handle identity. `intl/service`
  owns service lifetimes. Load a matching common and internationalization
  library pair from ICU 99 down to 74, with system libicucore as the macOS
  fallback. Keep the pair live for the process. Cache fixed symbols at
  their call sites. `locale`, `tags` and `values` handle locale and value
  queries. `collator`, `dates`, `display`, `lists`, `numbers`, `plurals`,
  `relative` and `segmenter` own the respective service operations.
  `parts` interprets field ranges. Own UTF-16 storage for the full native
  use and keep break and field positions in UTF-16 units. URL conversion
  independently uses nontransitional UTS 46 through idna without DNS
  length checks.
- **Crypto.** In `crypto/`, `handles` retains immutable key descriptions
  and OpenSSL keys or owned secret buffers. `fields` and `keys` translate
  validated key material. `bytes`, `derive`, `signature` and `cipher`
  perform the corresponding host operations. Retain worker inputs until
  completion, clear owned secret storage on last release, and free keys
  with their native owner. Use the HLD verification and wrap operations.
  Cipher failures surface as `ERR_INVALID_ARG_VALUE`.
- **Codecs.** Keep unconsumed input until the next pull. Return at most
  64 KiB per native call. Use zlib through libz-sys for DEFLATE, zlib and
  gzip and brotli-decompressor for Brotli. Only HTTP decoding accepts
  multiple gzip members. Release codec state on finish, failure or cancel.
- **Fetch.** A Blob slice owns a range of a shared immutable allocation.
  A read copies only that range. Return a reusable connection to the
  program's idle pool after the body permits reuse. Expire idle entries
  after four seconds, with eight per origin and 64 total. Drain at
  program shutdown. Run integrity digests on the worker pool.
- **WebSocket.** Obtain nonce and mask bytes from OpenSSL. Build the frame
  header, mask and masked bytes in one allocation. Start work on the next
  timer turn. Keep the task alive until completion, socket cancellation
  or loop shutdown.

### Native resource lifetime

A clone of a handle refers to the same state. Give each acquisition a
typed owner immediately. Its Drop releases the resource once on all exits,
including a failed partial initialization. A foreign callback borrows its
registered context only until it returns. Contain panics at the ABI
boundary. A native object mutated through a shared reference uses
interior mutability. Keep each unsafe operation local to the pointer or
foreign call and state the storage or lifetime fact its caller must prove.

## 6. Tests

### Contract checks

Compare the pinned sources, public declarations and overloads with the
common contract. Build each entry against its actual crate and execute
the globals-js clients with this provider. Match stdout, required stderr,
exit state and timing-independent observations. Include exception delivery
after main, cancellation during a callback, early wake, observer batching,
competing stream errors, live URL setters and Blob slice bounds.

### Native controls

Run the library tests with all Cargo features. Exercise the native owner
through normal close, failed acquisition and last-handle release. Include
independent formatter results, ICU field offsets, short buffers, interrupted
waits, a cancelled pending socket, codec truncation, and idle pool eviction.
Test host-dependent names and offsets on both supported platforms. Keep
provider-only controls separate from the count of shared programs.

### Paired measurements

`test/cost/web.rs` supplies the native comparison for the equivalent
portable operations. Use identical inputs and verify results before
comparing work. Record the source and emitted client lines separately
from provider and runtime files. A measurement cannot excuse a difference
in observable behavior.
