use genco::lang::dart;
use genco::quote;
use heck::{ToLowerCamelCase, ToUpperCamelCase};
use uniffi_bindgen::interface::{Argument, AsType, Callable, FfiType, Object, ObjectImpl, Type};
use uniffi_bindgen::ComponentInterface;

// use super::render::{AsRenderable, Renderable};
use super::render::TypeHelperRenderer;
use super::{callback_interface, compounds, custom, enums, objects, records};
use crate::gen::{primitives, CodeType};

pub struct DartCodeOracle;

impl DartCodeOracle {
    pub fn find(type_: &Type) -> Box<dyn CodeType> {
        type_.clone().as_type().as_codetype()
    }

    /// Sanitize a Dart function, method, field, parameter or enum value name,
    /// appending an underscore if Dart reserves it.
    pub fn sanitize_identifier(id: &str) -> String {
        if Self::is_reserved_identifier(id) {
            format!("{id}_")
        } else {
            id.to_string()
        }
    }

    /// Check if Dart rejects the given identifier as a name. Built-in identifiers
    /// such as `get` are valid names, except for types (see `sanitize_type_name`).
    pub fn is_reserved_identifier(id: &str) -> bool {
        RESERVED_IDENTIFIERS.contains(&id)
    }

    /// Sanitize a Dart type name. Types can't take a built-in identifier either.
    fn sanitize_type_name(id: &str) -> String {
        if Self::is_reserved_identifier(id) || BUILT_IN_IDENTIFIERS.contains(&id) {
            format!("{id}_")
        } else {
            id.to_string()
        }
    }

    /// Get the idiomatic Dart rendering of a class name (for enums, records, errors, etc).
    pub fn class_name(nm: &str) -> String {
        let name = Self::sanitize_type_name(&nm.to_upper_camel_case());
        // Handle the special case where the name is exactly "Error" to avoid conflicts with Dart's Exception
        if name == "Error" {
            "ErrorException".to_string()
        } else {
            // Only replace "Error" at the end of the name for other cases
            match name.strip_suffix("Error") {
                None => name,
                Some(stripped) => format!("{stripped}Exception"),
            }
        }
    }

    /// Get the idiomatic Dart rendering of a function name.
    pub fn fn_name(nm: &str) -> String {
        Self::sanitize_identifier(&nm.to_lower_camel_case())
    }

    /// Get the idiomatic Dart rendering of a variable name.
    pub fn var_name(nm: &str) -> String {
        Self::sanitize_identifier(&nm.to_lower_camel_case())
    }

    /// Keep the call-status pointer distinct from every lowered user argument.
    pub fn call_status_name(arguments: &[&Argument]) -> String {
        let names: Vec<_> = arguments.iter().map(|arg| Self::var_name(arg.name())).collect();
        let mut name = "status".to_owned();
        let mut suffix = 0;
        while names.contains(&name) {
            suffix += 1;
            name = format!("status{suffix}");
        }
        name
    }

    /// Get the idiomatic Dart rendering of an individual enum variant.
    pub fn enum_variant_name(nm: &str) -> String {
        Self::sanitize_identifier(&nm.to_lower_camel_case())
    }

    /// Get the idiomatic Dart rendering of an FFI callback function name
    pub fn ffi_callback_name(nm: &str) -> String {
        format!("Pointer<NativeFunction<{}>>", Self::callback_name(&nm.to_upper_camel_case()))
    }

    /// Helper method to generate the callback name based on `Type`.
    fn callback_name(name: &str) -> String {
        format!("Uniffi{}", name.to_upper_camel_case())
    }

    ///// Get the idiomatic Dart rendering of an exception name
    // pub fn error_name(nm: &str) -> String {
    //     let name = Self::class_name(nm);
    //     match name.strip_suffix("Error") {
    //         None => name,
    //         Some(stripped) => format!("{stripped}Exception"),
    //     }
    // }

    pub fn infer_ffi_module<F>(ci: &ComponentInterface, fallback: F) -> String
    where
        F: FnOnce() -> String,
    {
        ci.iter_ffi_function_definitions()
            .next()
            .and_then(|f| {
                let name = f.name();
                name.strip_prefix("uniffi_")
                    .and_then(|rest| rest.split("_fn_").next())
                    .map(|s| s.replace('-', "_"))
            })
            .unwrap_or_else(|| {
                let fallback_value = fallback();
                fallback_value.replace('-', "_")
            })
    }

    // TODO: Replace instances of `generate_ffi_dart_type` with ffi_type_label
    pub fn ffi_dart_type_label(ffi_type: Option<&FfiType>) -> dart::Tokens {
        if let Some(ret_type) = ffi_type {
            match ret_type {
                FfiType::Int8 => quote!(int),
                FfiType::UInt8 => quote!(int),
                FfiType::Int16 => quote!(int),
                FfiType::UInt16 => quote!(int),
                FfiType::Int32 => quote!(int),
                FfiType::UInt32 => quote!(int),
                FfiType::Int64 => quote!(int),
                FfiType::UInt64 => quote!(int),
                FfiType::Float32 => quote!(double),
                FfiType::Float64 => quote!(double),
                FfiType::RustBuffer(_) => quote!(RustBuffer),
                FfiType::ForeignBytes => quote!(ForeignBytes),
                // UniFFI 0.29 uses `Handle` only for Rust futures: a `u64`, also on 32-bit.
                FfiType::Handle => quote!(int),
                // UniFFI 0.29: objects cross the FFI as `Arc` pointers.
                FfiType::RustArcPtr(_) => quote!(Pointer<Void>),
                FfiType::Callback(name) => quote!($(Self::ffi_callback_name(name))),
                FfiType::Reference(inner) => quote!($(Self::ffi_type_label_by_reference(inner))),
                _ => panic!("Unimplemented FfiType: {ret_type:?}"), // Fallback implementation
            }
        } else {
            quote!(void)
        }
    }

    pub fn ffi_native_type_label(ffi_ret_type: Option<&FfiType>) -> dart::Tokens {
        if let Some(ret_type) = ffi_ret_type {
            match ret_type {
                FfiType::Int8 => quote!(Int8),
                FfiType::UInt8 => quote!(Uint8),
                FfiType::Int16 => quote!(Int16),
                FfiType::UInt16 => quote!(Uint16),
                FfiType::Int32 => quote!(Int32),
                FfiType::UInt32 => quote!(Uint32),
                FfiType::Int64 => quote!(Int64),
                FfiType::UInt64 => quote!(Uint64),
                FfiType::Float32 => quote!(Float),
                FfiType::Float64 => quote!(Double),
                FfiType::RustBuffer(_) => quote!(RustBuffer),
                FfiType::ForeignBytes => quote!(ForeignBytes),
                // UniFFI 0.29 uses `Handle` only for Rust futures: a `u64`, also on 32-bit.
                FfiType::Handle => quote!(Uint64),
                // UniFFI 0.29: objects cross the FFI as `Arc` pointers.
                FfiType::RustArcPtr(_) => quote!(Pointer<Void>),
                FfiType::Callback(name) => quote!($(Self::ffi_callback_name(name))),
                FfiType::Reference(inner) => quote!($(Self::ffi_type_label_by_reference(inner))),
                _ => panic!("Unimplemented FfiType: {ret_type:?}"), // Fallback implementation
            }
        } else {
            quote!(void)
        }
    }

    fn ffi_type_label_by_reference(ffi_type: &FfiType) -> dart::Tokens {
        match ffi_type {
            FfiType::Int8 => quote!(Int8),
            FfiType::UInt8 => quote!(Uint8),
            FfiType::Int16 => quote!(Int16),
            FfiType::UInt16 => quote!(Uint16),
            FfiType::Int32 => quote!(Int32),
            FfiType::UInt32 => quote!(Uint32),
            FfiType::Int64 => quote!(Int64),
            FfiType::UInt64 => quote!(Uint64),
            FfiType::Float32 => quote!(Float),
            FfiType::Float64 => quote!(Double),
            FfiType::RustBuffer(_) => quote!(RustBuffer),
            FfiType::Handle => quote!(Pointer<Uint64>),
            FfiType::Callback(name) => quote!(Pointer<$(Self::ffi_callback_name(name))>),
            FfiType::Struct(name) => quote!(Pointer<$(Self::ffi_struct_name(name))>),
            _ => quote!(Pointer<Void>), // Fallback implementation
        }
    }

    pub fn ffi_struct_name(name: &str) -> dart::Tokens {
        quote!($(format!("Uniffi{}", name.to_upper_camel_case())))
    }

    // pub fn convert_from_rust_buffer(ty: &Type, inner: dart::Tokens) -> dart::Tokens {
    //     match ty {
    //         Type::Object { .. } => inner,
    //         Type::String | Type::Optional { .. } => quote!($(inner).asUint8List()),
    //         _ => inner,
    //     }
    // }

    // pub fn convert_to_rust_buffer(ty: &Type, inner: dart::Tokens) -> dart::Tokens {
    //     match ty {
    //         Type::Object { .. } => inner,
    //         Type::String | Type::Optional { .. } | Type::Enum { .. } | Type::Sequence { .. } => {
    //             quote!(toRustBuffer($inner))
    //         }
    //         _ => inner,
    //     }
    // }

    /// Lower arguments in a transaction, then suspend tracking while Rust owns them.
    pub fn scoped_ffi_call(
        ffi_name: &str,
        arguments: &[&Argument],
        receiver: bool,
        status: Option<dart::Tokens>,
        overrides: Option<&[dart::Tokens]>,
        type_helper: &dyn TypeHelperRenderer,
    ) -> dart::Tokens {
        let mut names: std::collections::HashSet<String> =
            arguments.iter().map(|arg| Self::var_name(arg.name())).collect();
        // The status variable belongs to the enclosing rustCall closure.
        names.insert("status".into());
        let mut unique = |base: &str| {
            let mut name = base.to_owned();
            let mut suffix = 0;
            while !names.insert(name.clone()) {
                suffix += 1;
                name = format!("{base}{suffix}");
            }
            name
        };
        let scope = unique("uniffiArguments");
        let mut lowered = Vec::new();
        if receiver {
            lowered.push(quote!(uniffiClonePointer()));
        }
        if let Some(expressions) = overrides {
            lowered.extend_from_slice(expressions);
        } else {
            lowered.extend(
                arguments
                    .iter()
                    .map(|arg| Self::lower_arg_with_callback_handling(arg, type_helper)),
            );
        }
        let needs_ownership =
            receiver || arguments.iter().any(|arg| Self::argument_owns_resources(&arg.as_type()));
        if !needs_ownership {
            return quote!(uniffiWithoutArgumentTracking(() => $ffi_name(
                $(for expression in &lowered => $expression,)
                $(if let Some(status) = &status => $status)
            )));
        }
        let prepared: Vec<_> = lowered
            .into_iter()
            .enumerate()
            .map(|(i, expression)| (unique(&format!("uniffiArg{i}")), expression))
            .collect();
        quote! {
            uniffiWithArguments(($(&scope)) {
                $(for (name, expression) in &prepared => final $name = $expression;)
                return $(&scope).call(() => $ffi_name(
                    $(for (name, _) in &prepared => $name,)
                    $(if let Some(status) = &status => $status)
                ));
            }$(if let Some(status) = &status => , $status))
        }
    }

    fn argument_owns_resources(ty: &Type) -> bool {
        match ty {
            Type::Boolean
            | Type::UInt8
            | Type::UInt16
            | Type::UInt32
            | Type::UInt64
            | Type::Int8
            | Type::Int16
            | Type::Int32
            | Type::Int64
            | Type::Float32
            | Type::Float64 => false,
            Type::Custom { builtin, .. } => Self::argument_owns_resources(builtin),
            _ => true,
        }
    }

    pub fn type_lower_fn(
        ty: &Type,
        inner: dart::Tokens,
        type_helper: &dyn TypeHelperRenderer,
    ) -> dart::Tokens {
        let inner = super::unsigned::normalize_for_lower(ty, inner, type_helper);
        match ty {
            Type::Int8
            | Type::Int16
            | Type::Int32
            | Type::Int64
            | Type::UInt8
            | Type::UInt16
            | Type::UInt32
            | Type::UInt64 => {
                quote!($(ty.as_codetype().ffi_converter_name()).lower($inner))
            }
            Type::Float32 | Type::Float64 => inner,
            Type::Boolean
            | Type::Duration
            | Type::String
            | Type::Object { .. }
            | Type::Enum { .. }
            | Type::Optional { .. }
            | Type::Record { .. } => {
                quote!($(ty.as_codetype().ffi_converter_name()).lower($inner))
            }
            _ => quote!($(ty.as_codetype().ffi_converter_name()).lower($inner)), // Fallback implementation
        }
    }

    /// With @Native, async functions are called directly by name
    pub fn async_poll(callable: impl Callable, ci: &ComponentInterface) -> dart::Tokens {
        let ffi_func = callable.ffi_rust_future_poll(ci);
        quote!($ffi_func)
    }

    /// With @Native, async functions are called directly by name
    pub fn async_complete(callable: impl Callable, ci: &ComponentInterface) -> dart::Tokens {
        let ffi_func = callable.ffi_rust_future_complete(ci);
        quote!($ffi_func)
    }

    /// With @Native, async functions are called directly by name
    pub fn async_free(callable: impl Callable, ci: &ComponentInterface) -> dart::Tokens {
        let ffi_func = callable.ffi_rust_future_free(ci);
        quote!($ffi_func)
    }

    /// The NativeFinalizer that frees the call's Rust future if its isolate
    /// exits first: the component's one for the future's free function, or
    /// none in dispatch mode, which has no free thread.
    pub fn async_finalizer(
        callable: impl Callable,
        type_helper: &dyn TypeHelperRenderer,
    ) -> dart::Tokens {
        if type_helper.callback_dispatch() {
            return quote!(null);
        }
        let free = callable.ffi_rust_future_free(type_helper.get_ci());
        quote!($(Self::future_finalizer_name(&free)))
    }

    /// The component's NativeFinalizer for the Rust futures that `free` frees.
    pub fn future_finalizer_name(free: &str) -> String {
        format!("_uniffiFinalizer_{free}")
    }

    /// Get the idiomatic Dart rendering of a class name based on `Type`.
    pub fn dart_type_label(type_: Option<&Type>) -> dart::Tokens {
        if let Some(ret_type) = type_ {
            match ret_type {
                Type::UInt8
                | Type::UInt16
                | Type::UInt32
                | Type::Int8
                | Type::Int16
                | Type::Int32
                | Type::Int64 => quote!(int),
                Type::UInt64 => quote!(uniffiCore.BigInt),
                Type::Float32 | Type::Float64 => quote!(double),
                Type::Boolean => quote!(bool),
                Type::Bytes => quote!(Uint8List),
                Type::String => quote!(String),
                Type::Timestamp => quote!(DateTime),
                Type::Duration => quote!(Duration),
                // Reference types
                Type::Object { name, .. } => {
                    let class_name = &DartCodeOracle::class_name(name);
                    quote!($class_name)
                }
                Type::Optional { inner_type } => {
                    let inner = DartCodeOracle::dart_type_label(Some(inner_type));
                    quote!($inner?)
                }
                Type::Sequence { inner_type } => {
                    let inner = DartCodeOracle::dart_type_label(Some(inner_type));
                    quote!(List<$inner>)
                }
                Type::Map { key_type, value_type, .. } => {
                    let key = DartCodeOracle::dart_type_label(Some(key_type));
                    let value = DartCodeOracle::dart_type_label(Some(value_type));
                    quote!(Map<$key, $value>)
                }
                Type::Enum { name, .. } => {
                    let enum_name = &DartCodeOracle::class_name(name);
                    quote!($enum_name)
                }
                Type::Record { name, .. } => {
                    let rec_name = &DartCodeOracle::class_name(name);
                    quote!($rec_name)
                }
                Type::Custom { name, .. } => {
                    let type_name = &DartCodeOracle::class_name(name);
                    quote!($type_name)
                }
                _ => quote!(dynamic),
            }
        } else {
            quote!(void)
        }
    }

    /// Use UniFFI's wire representation for callback signatures as well as ordinary calls.
    pub fn native_type_label(native_ret_type: Option<&Type>) -> dart::Tokens {
        match native_ret_type {
            Some(ty) => Self::ffi_native_type_label(Some(&FfiType::from(ty))),
            None => quote!(Void),
        }
    }

    pub fn native_dart_type_label(native_ret_type: Option<&Type>) -> dart::Tokens {
        Self::ffi_dart_type_label(native_ret_type.map(FfiType::from).as_ref())
    }

    // Method to get the appropriate callback parameter type
    pub fn callback_param_type(arg_type: &Type, arg_name: &str) -> dart::Tokens {
        let type_label = DartCodeOracle::native_dart_type_label(Some(arg_type));
        quote!($type_label $arg_name)
    }

    // Method to generate code for handling callback return values
    pub fn callback_return_handling(
        ret_type: &Type,
        method_name: &str,
        args: Vec<dart::Tokens>,
        call_status: &str,
    ) -> dart::Tokens {
        match ret_type {
            // A custom type's own converter lowers it to its builtin's FFI
            // value, which the final arm writes to the slot for that FFI type.
            // It must not recurse into the builtin's converter: a custom type
            // configured with `custom_types` isn't the builtin in Dart.
            Type::Boolean => {
                // For boolean return values
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.value = result ? 1 : 0;
                )
            }
            Type::UInt8
            | Type::UInt16
            | Type::UInt32
            | Type::UInt64
            | Type::Int8
            | Type::Int16
            | Type::Int32
            | Type::Int64 => {
                // For primitive integer return values
                let lowered = ret_type.as_codetype().ffi_converter_name();
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.value = $lowered.lower(result);
                )
            }
            Type::Float32 | Type::Float64 => {
                // For float return values
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.value = result;
                )
            }
            Type::Optional { .. } => {
                // For optional return values, use the Optional FfiConverter which already
                // handles the discriminant byte encoding correctly.
                let ffi_converter = ret_type.as_codetype().ffi_converter_name();
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.ref = $ffi_converter.lower(result);
                )
            }
            Type::String => {
                // For string return values
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.ref = FfiConverterString.lower(result);
                    $call_status.code = CALL_SUCCESS;
                )
            }
            Type::CallbackInterface { .. } => {
                let lowered = ret_type.as_codetype().ffi_converter_name();
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.value = $lowered.lower(result).address;
                )
            }
            Type::Object { .. } => {
                let lowered = ret_type.as_codetype().ffi_converter_name();
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    outReturn.value = $lowered.lower(result);
                )
            }
            Type::Sequence { inner_type } => {
                if let Type::Int32 = **inner_type {
                    // For int32 sequence return values
                    quote!(
                        final result = obj.$method_name($(for arg in &args => $arg,));
                        outReturn.ref = FfiConverterSequenceInt32.lower(result);
                    )
                } else {
                    // For other sequence types
                    let lowered = ret_type.as_codetype().ffi_converter_name();
                    quote!(
                        final result = obj.$method_name($(for arg in &args => $arg,));
                        outReturn.ref = $lowered.lower(result);
                    )
                }
            }
            _ => {
                let lowered = ret_type.as_codetype().ffi_converter_name();
                let destination = match FfiType::from(ret_type) {
                    FfiType::RustBuffer(_) => quote!(outReturn.ref),
                    _ => quote!(outReturn.value),
                };
                quote!(
                    final result = obj.$method_name($(for arg in &args => $arg,));
                    $destination = $lowered.lower(result);
                )
            }
        }
    }

    // Method to get the appropriate return type for callback functions
    pub fn callback_out_return_type(ret_type: Option<&Type>) -> dart::Tokens {
        let native_type = Self::native_type_label(ret_type);
        quote!(Pointer<$native_type>)
    }

    // Method to handle void return values in callbacks
    pub fn callback_void_handling(
        method_name: &str,
        args: Vec<dart::Tokens>,
        call_status: &str,
    ) -> dart::Tokens {
        quote!(
            obj.$method_name($(for arg in &args => $arg,));
            $call_status.code = CALL_SUCCESS;
        )
    }

    // Method to get the appropriate lift expression for callback arguments with indexed variable names
    pub fn callback_arg_lift_indexed(
        arg_type: &Type,
        arg_name: &str,
        arg_idx: usize,
    ) -> dart::Tokens {
        // Use index-based variable names to avoid conflicts
        if let Type::Boolean = arg_type {
            quote!(final _uniffiBoolArg$(arg_idx) = $arg_name == 1;)
        } else if let Type::CallbackInterface { .. } = arg_type {
            let converter = arg_type.as_codetype().ffi_converter_name();
            quote!(final _uniffiArg$(arg_idx) = $converter.lift(Pointer<Void>.fromAddress($arg_name));)
        } else if let Type::Bytes = arg_type {
            quote!(final _uniffiArg$(arg_idx) = FfiConverterUint8List.lift($arg_name);)
        } else if let Type::String = arg_type {
            quote!(final _uniffiArg$(arg_idx) = FfiConverterString.lift($arg_name);)
        } else if let Type::Optional { inner_type } = arg_type {
            if let Type::String = **inner_type {
                quote!(final _uniffiArg$(arg_idx) = FfiConverterOptionalString.lift($arg_name);)
            } else {
                let converter = arg_type.as_codetype().ffi_converter_name();
                quote!(final _uniffiArg$(arg_idx) = $converter.lift($arg_name);)
            }
        } else if let Type::Sequence { inner_type } = arg_type {
            if let Type::Int32 = **inner_type {
                quote!(final _uniffiArg$(arg_idx) = FfiConverterSequenceInt32.lift($arg_name);)
            } else {
                let converter = arg_type.as_codetype().ffi_converter_name();
                quote!(final _uniffiArg$(arg_idx) = $converter.lift($arg_name);)
            }
        } else {
            let converter = arg_type.as_codetype().ffi_converter_name();
            quote!(final _uniffiArg$(arg_idx) = $converter.lift($arg_name);)
        }
    }

    // Method to get argument name for a callback method based on type and index
    pub fn callback_arg_name(arg_type: &Type, arg_idx: usize) -> dart::Tokens {
        if let Type::Boolean = arg_type {
            quote!(_uniffiBoolArg$(arg_idx))
        } else {
            quote!(_uniffiArg$(arg_idx))
        }
    }

    /// Lower argument with special handling for callback traits
    pub fn lower_arg_with_callback_handling(
        arg: &Argument,
        type_helper: &dyn TypeHelperRenderer,
    ) -> dart::Tokens {
        let name = Self::var_name(arg.name());
        let base_lower = Self::type_lower_fn(&arg.as_type(), quote!($name), type_helper);
        match arg.as_type() {
            Type::Object { imp: ObjectImpl::CallbackTrait, .. } => base_lower,
            Type::CallbackInterface { .. } => quote!($base_lower.address),
            _ => base_lower,
        }
    }

    pub fn object_interface_name(_ci: &ComponentInterface, obj: &Object) -> String {
        let class_name = Self::class_name(obj.name());
        if obj.has_callback_interface() || obj.is_trait_interface() {
            class_name
        } else {
            format!("{class_name}Interface")
        }
    }

    pub fn trait_interface_name(ci: &ComponentInterface, name: &str) -> String {
        if let Some(obj) = ci.get_object_definition(name) {
            let class_name = Self::class_name(obj.name());
            if obj.has_callback_interface() || obj.is_trait_interface() {
                class_name
            } else {
                Self::object_interface_name(ci, obj)
            }
        } else if let Some(callback) = ci.get_callback_interface_definition(name) {
            Self::class_name(callback.name())
        } else {
            Self::class_name(name)
        }
    }
}

/// Words Dart rejects as any identifier: its reserved words, plus `await` and
/// `yield`, which are reserved inside async and generator bodies, where the
/// bindings use names. See https://dart.dev/language/keywords.
///
/// Built-in identifiers such as `get`, `set` or `external` and contextual
/// keywords such as `async` or `on` aren't here. They're valid names for
/// functions, methods, fields, parameters and enum values, so they're kept.
pub static RESERVED_IDENTIFIERS: [&str; 35] = [
    "assert", "await", "break", "case", "catch", "class", "const", "continue", "default", "do",
    "else", "enum", "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null",
    "rethrow", "return", "super", "switch", "this", "throw", "true", "try", "var", "void", "while",
    "with", "yield",
];

/// Dart's built-in identifiers. They're valid member names, but not type names.
/// An upper-camel-case name can only collide with `Function`.
pub static BUILT_IN_IDENTIFIERS: [&str; 23] = [
    "abstract",
    "as",
    "covariant",
    "deferred",
    "dynamic",
    "export",
    "extension",
    "external",
    "factory",
    "Function",
    "get",
    "implements",
    "import",
    "interface",
    "late",
    "library",
    "mixin",
    "operator",
    "part",
    "required",
    "set",
    "static",
    "typedef",
];

pub trait AsCodeType {
    fn as_codetype(&self) -> Box<dyn CodeType>;
}

impl<T: AsType> AsCodeType for T {
    fn as_codetype(&self) -> Box<dyn CodeType> {
        match self.as_type() {
            Type::UInt8 => Box::new(primitives::UInt8CodeType),
            Type::Int8 => Box::new(primitives::Int8CodeType),
            Type::UInt16 => Box::new(primitives::UInt16CodeType),
            Type::Int16 => Box::new(primitives::Int16CodeType),
            Type::UInt32 => Box::new(primitives::UInt32CodeType),
            Type::Int32 => Box::new(primitives::Int32CodeType),
            Type::UInt64 => Box::new(primitives::UInt64CodeType),
            Type::Int64 => Box::new(primitives::Int64CodeType),
            Type::Float32 => Box::new(primitives::Float32CodeType),
            Type::Float64 => Box::new(primitives::Float64CodeType),
            Type::Boolean => Box::new(primitives::BooleanCodeType),
            Type::String => Box::new(primitives::StringCodeType),
            Type::Duration => Box::new(primitives::DurationCodeType),
            Type::Timestamp => Box::new(primitives::TimestampCodeType),
            Type::Bytes => Box::new(primitives::BytesCodeType),
            Type::Object { name, imp, .. } => Box::new(objects::ObjectCodeType::new(name, imp)),
            Type::Optional { inner_type } => {
                Box::new(compounds::OptionalCodeType::new(self.as_type(), *inner_type))
            }
            Type::Sequence { inner_type } => {
                Box::new(compounds::SequenceCodeType::new(self.as_type(), *inner_type))
            }
            Type::Map { key_type, value_type, .. } => {
                Box::new(compounds::MapCodeType::new(self.as_type(), *key_type, *value_type))
            }
            Type::Enum { name, .. } => Box::new(enums::EnumCodeType::new(name)),
            Type::Record { name, .. } => Box::new(records::RecordCodeType::new(name)),
            Type::CallbackInterface { name, .. } => {
                Box::new(callback_interface::CallbackInterfaceCodeType::new(name, self.as_type()))
            }
            Type::Custom { name, module_path, builtin } => {
                Box::new(custom::CustomCodeType::new(name, module_path, builtin))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_identifiers_stay_member_names() {
        for word in ["get", "set", "external", "deferred", "required", "async", "on", "static"] {
            assert_eq!(DartCodeOracle::fn_name(word), word);
            assert_eq!(DartCodeOracle::var_name(word), word);
            assert_eq!(DartCodeOracle::enum_variant_name(word), word);
        }
    }

    #[test]
    fn reserved_words_are_escaped() {
        assert_eq!(DartCodeOracle::fn_name("class"), "class_");
        assert_eq!(DartCodeOracle::var_name("await"), "await_");
        assert_eq!(DartCodeOracle::var_name("yield"), "yield_");
        assert_eq!(DartCodeOracle::enum_variant_name("Default"), "default_");
    }

    #[test]
    fn built_in_identifiers_are_escaped_as_type_names() {
        assert_eq!(DartCodeOracle::class_name("function"), "Function_");
        assert_eq!(DartCodeOracle::class_name("get"), "Get");
    }
}
