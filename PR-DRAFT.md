<!-- Draft PR description. Not for merging: remove this file before opening the PR. -->

# Keep Dart built-in identifiers as names

`sanitize_identifier` appends `_` to every word in `RESERVED_IDENTIFIERS`, and
that list mixes Dart's reserved words with its built-in identifiers (`get`,
`set`, `external`, `deferred`, `factory`, ...) and contextual keywords
(`async`, `on`, `show`, `sync`, ...). Only the reserved words are a problem as
names. The others are valid function, method, field, parameter and enum value
names, so a Rust method `get` became `get_()`, a field `set` became `set_` and
an enum variant `External` became `external_`, for no reason.

Names now escape only the 35 words Dart rejects as any identifier: its 33
reserved words, plus `await` and `yield`, which are reserved inside async and
generator bodies, where the bindings use names. Type names also escape the
built-in identifiers, which Dart doesn't allow as types. Of those, an
upper-camel-case name can only produce `Function`, so a type named `function`
still becomes `Function_`.

### Breaking change

Every generated name that ended in an escaped built-in identifier or
contextual keyword loses its `_`: `get_()` becomes `get()`, `set_:` becomes
`set:`, and so on. Four existing fixtures used such names (`callback-ffi-types`,
`time-types`, `dart_async` and `simple-fns`) and now use the plain ones. The
CHANGELOG lists it under breaking changes. #188's `type-limits` test calls
`U64Box.get_()`, so whichever of the two lands second needs `get()` there.

### How the list was checked

I generated a Dart file for each word in each position the bindings use, and
ran `dart analyze` with Dart 3.14.1. The positions were top-level functions,
sync, async, static and overriding methods, method tear-offs, named, factory and
redirecting constructors, dot shorthands, fields set through `required this.x`
and positional initializers, named and positional parameters, closure
parameters, locals, enum values, `external` fields of an FFI `Struct`, getters
and string interpolation, each used from an async body. The 27 built-in
identifiers and contextual keywords pass in every position. The 33 reserved
words fail in every one, except that `new` works as a constructor name, and
`await` and `yield` fail everywhere but in string interpolation. As a type
name, every reserved word and built-in identifier fails.

### Testing

The new `builtin-identifiers` fixture uses each of the 27 words as a top-level
function, a sync and an async method, a sync and an async named constructor, a
record field, a function argument, an enum value, a variant field, a callback
interface method and argument, and an async foreign trait method, and calls
each through FFI. Two data-carrying variants are named `Set` and `External`. It
also checks that reserved words (fields `class`, `await`, `default` and
`yield`, enum values `class`, `new` and `default`) and a record named `Function`
stay escaped. Unit tests cover the naming functions. The `keywords` fixture,
which isn't in the workspace, now expects `async`.

On main at `9e212d1`, `cargo test --all --all-features` passes on macOS arm64
with Dart 3.14.1: all 29 fixture test targets, 318 Dart cases. CI's
`cargo clippy` command and `cargo fmt --check` are clean.
