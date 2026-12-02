// Dart's built-in identifiers (`get`, `set`, `external`, ...) and contextual
// keywords (`async`, `on`, `show`, ...) are valid names for functions, methods,
// fields, parameters and enum values, so the bindings keep them as they are.
// Each one appears here in each of those positions. Rust needs raw identifiers
// for `abstract`, `as`, `async` and `static`. At the end, reserved words and a
// type named `Function` check that the bindings still escape what Dart rejects.

use std::sync::Arc;

fn name(raw: &str) -> String {
    raw.trim_start_matches("r#").to_owned()
}

macro_rules! words {
    ($($word:ident $variant:ident),* $(,)?) => {
        $(
            /// A top-level function named after the word.
            #[uniffi::export]
            pub fn $word() -> String {
                name(stringify!($word))
            }
        )*

        /// Sync methods named after each word.
        #[derive(uniffi::Object)]
        pub struct Words;

        #[uniffi::export]
        impl Words {
            #[uniffi::constructor]
            pub fn new() -> Arc<Self> {
                Arc::new(Self)
            }

            $(
                pub fn $word(&self) -> String {
                    name(stringify!($word))
                }
            )*
        }

        /// Async methods named after each word.
        #[derive(uniffi::Object)]
        pub struct AsyncWords;

        #[uniffi::export]
        impl AsyncWords {
            #[uniffi::constructor]
            pub fn new() -> Arc<Self> {
                Arc::new(Self)
            }

            $(
                pub async fn $word(&self) -> String {
                    name(stringify!($word))
                }
            )*
        }

        /// A named constructor per word, sync and async.
        #[derive(uniffi::Object)]
        pub struct Built {
            by: String,
        }

        #[uniffi::export]
        impl Built {
            $(
                #[uniffi::constructor]
                pub fn $word() -> Arc<Self> {
                    Arc::new(Self { by: name(stringify!($word)) })
                }
            )*

            pub fn by(&self) -> String {
                self.by.clone()
            }
        }

        #[derive(uniffi::Object)]
        pub struct AsyncBuilt {
            by: String,
        }

        #[uniffi::export]
        impl AsyncBuilt {
            $(
                #[uniffi::constructor]
                pub async fn $word() -> Arc<Self> {
                    Arc::new(Self { by: name(stringify!($word)) })
                }
            )*

            pub fn by(&self) -> String {
                self.by.clone()
            }
        }

        /// A record field per word.
        #[derive(uniffi::Record)]
        pub struct Fields {
            $(pub $word: u8,)*
        }

        #[uniffi::export]
        pub fn fields_sum(fields: Fields) -> u32 {
            0 $(+ u32::from(fields.$word))*
        }

        #[uniffi::export]
        pub fn fields_echo(fields: Fields) -> Fields {
            fields
        }

        /// An argument per word.
        #[uniffi::export]
        #[allow(clippy::too_many_arguments)]
        pub fn arguments_sum($($word: u8),*) -> u32 {
            0 $(+ u32::from($word))*
        }

        /// An enum value per word.
        #[derive(uniffi::Enum, Clone, Copy)]
        pub enum Word {
            $($variant,)*
        }

        #[uniffi::export]
        pub fn word_name(word: Word) -> String {
            match word {
                $(Word::$variant => name(stringify!($word)),)*
            }
        }

        #[uniffi::export]
        pub fn all_words() -> Vec<Word> {
            vec![$(Word::$variant,)*]
        }

        /// A variant field per word, and variants named after words, which
        /// bindings with a factory per variant name `Holder.set` and
        /// `Holder.external`.
        #[derive(uniffi::Enum)]
        pub enum Holder {
            Fields { $($word: u8,)* },
            Set(u8),
            External { value: u8 },
            Empty,
        }

        #[uniffi::export]
        pub fn holder_sum(holder: Holder) -> u32 {
            match holder {
                Holder::Fields { $($word,)* } => 0 $(+ u32::from($word))*,
                Holder::Set(value) | Holder::External { value } => u32::from(value),
                Holder::Empty => 0,
            }
        }

        /// Callback interface methods named after each word, and arguments
        /// named after each word.
        #[uniffi::export(callback_interface)]
        pub trait Callbacks: Send + Sync {
            $(fn $word(&self) -> String;)*
            #[allow(clippy::too_many_arguments)]
            fn sum(&self, $($word: u8),*) -> u32;
        }

        #[uniffi::export]
        pub fn call_callbacks(callbacks: Box<dyn Callbacks>) -> Vec<String> {
            vec![$(callbacks.$word(),)*]
        }

        #[uniffi::export]
        pub fn call_callback_sum(callbacks: Box<dyn Callbacks>) -> u32 {
            let mut next = 0u8;
            $(
                next += 1;
                let $word = next;
            )*
            callbacks.sum($($word),*)
        }

        /// Async foreign trait methods named after each word.
        #[uniffi::export(with_foreign)]
        #[async_trait::async_trait]
        pub trait AsyncCallbacks: Send + Sync {
            $(async fn $word(&self) -> String;)*
        }

        #[uniffi::export]
        pub async fn call_async_callbacks(callbacks: Arc<dyn AsyncCallbacks>) -> Vec<String> {
            let mut names = Vec::new();
            $(names.push(callbacks.$word().await);)*
            names
        }
    };
}

words! {
    r#abstract Abstract,
    r#as As,
    r#async Async,
    covariant Covariant,
    deferred Deferred,
    dynamic Dynamic,
    export Export,
    extension Extension,
    external External,
    factory Factory,
    get Get,
    hide Hide,
    implements Implements,
    import Import,
    interface Interface,
    late Late,
    library Library,
    mixin Mixin,
    on On,
    operator Operator,
    part Part,
    required Required,
    set Set,
    show Show,
    r#static Static,
    sync Sync,
    typedef Typedef,
}

/// Dart rejects reserved words as any name, and built-in identifiers as type
/// names, so these stay escaped: `Function_`, `class_`, `await_`, `default_`,
/// `yield_`, and the enum values `class_`, `new_` and `default_`.
#[derive(uniffi::Record)]
pub struct Function {
    pub class: u8,
    pub r#await: u8,
    pub default: u8,
    pub r#yield: u8,
}

#[uniffi::export]
pub fn function_sum(function: Function) -> u32 {
    u32::from(function.class)
        + u32::from(function.r#await)
        + u32::from(function.default)
        + u32::from(function.r#yield)
}

#[derive(uniffi::Enum, Clone, Copy)]
pub enum Reserved {
    Class,
    New,
    Default,
}

#[uniffi::export]
pub fn reserved_name(reserved: Reserved) -> String {
    match reserved {
        Reserved::Class => "class".to_owned(),
        Reserved::New => "new".to_owned(),
        Reserved::Default => "default".to_owned(),
    }
}

uniffi::include_scaffolding!("api");
