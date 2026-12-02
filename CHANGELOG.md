# Changelog

All notable changes to uniffi-dart will be documented in this file.

## Unreleased

### Breaking changes

- **BREAKING**: Deliver async callback methods and callback frees through
  `NativeCallable.listener`, so Rust can call them from any thread (#161). They
  now run on a later event-loop turn, even on the isolate's own thread. Await
  the new `uniffiCallbackBarrier()` to wait for calls that are already queued.
  Rust's cancellation of an async callback is no longer forwarded to Dart. See
  [docs/callback-threads.md](docs/callback-threads.md).
- **BREAKING**: Keep Dart's built-in identifiers and contextual keywords, such
  as `get`, `set`, `external` and `async`, as function, method, field,
  parameter and enum value names, instead of appending `_`. Only Dart's
  reserved words, plus `await` and `yield`, are still escaped, and type names
  also escape built-in identifiers such as `Function`.

### Changes

- Generate a callback relay library (`uniffi_dispatch/`) for every component
  with callbacks. When it's bundled as a second native asset, Rust can call
  every callback, including synchronous methods that return a value or throw,
  from any thread (#161). Calls on the owning isolate's thread run inline, and
  calls for an isolate that has exited fail instead of crashing. Without it,
  the bindings log which synchronous callbacks will abort off the isolate's
  thread. See [docs/callback-threads.md](docs/callback-threads.md).
- `callback_dispatch` shares the relay's runtime, and wakes the isolate through
  a port instead of a `NativeCallable.listener`. Rebuild its companion crate.
- Map custom types to Dart types with `[bindings.dart.custom_types.<Name>]`,
  using the keys UniFFI's Kotlin and Swift bindings accept: `type_name`,
  `imports`, `lift` and `lower`, and the older `into_custom` and `from_custom`.
  Unconfigured custom types are unchanged. See
  [docs/custom-types.md](docs/custom-types.md).

### Fixes

- Give callback handles a random per-isolate prefix on 64-bit targets, so
  handles left over from before a hot restart can't reach objects in the new
  isolate
- Generate each callback type's callback functions, function pointers and
  vtable as static members of a `UniffiCallbackInterface<Name>Impl` class.
  As top-level `{trait}{Method}`, `{trait}FreeCallback` and `init{Trait}VTable`
  functions they could collide with exported functions and with each other,
  and the bindings didn't compile. Code that called them directly needs the
  class prefix.

## v0.2.1+v0.31.2

### Changes

- Upgrade uniffi-rs from v0.31.1 to v0.31.2 (#146)

### Fixes

- Fix name mangling for all-caps acronym identifiers (#145)
- Register recursive type helpers so recursive types generate correctly (#138)
- Generate Rust-backed proxies for callback trait interfaces and handle
  tagged callback interface pointers (#135)
- Make the ordering of generated Dart type helpers deterministic (#134)

## v0.2.0+v0.31.1

### Breaking changes

- **BREAKING**: Upgrade uniffi-rs from v0.30.0 to v0.31.1 (#125)

### Fixes

- Generate FfiConverter for Sequence/Optional of records in callback interfaces (#117)
- Fix Dart error object renaming (#120)
- Use Optional FfiConverter's `lower()` for inner types to avoid double-wrapping nullable records in callback return values (#121)
- Make nullable record fields optional in Dart constructors (#122)

## v0.1.0+v0.30.0

Initial release of uniffi-dart targeting uniffi-rs v0.30.0.

### Dart binding generation

- All primitive types with bounds checking
- Strings, bytes, optionals, sequences, and maps
- Records with default values and named constructors
- Enums (flat and complex) with variant support
- Objects with constructors, methods, and disposable pattern
- Error types and exception handling
- Custom types
- Durations and timestamps

### Async support

- Async/Future support for functions, methods, and constructors
- Callback interfaces (UDL and proc-macro)
- Trait interfaces
- Stream support via extension macros

### Code generation

- Named parameters for generated functions and objects
- Multiple namespace support
- Dart Native Assets with `@Native` annotations
- Configurable library loading strategy
- Formatted generated Dart code

### Testing

- Comprehensive test suite
- CI with downstream testing (rust-payjoin and bdk-dart)
