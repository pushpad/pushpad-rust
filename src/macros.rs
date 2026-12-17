/// Generates chainable setters for the `Option` fields of a params struct.
///
/// - `string field;` takes `impl Into<String>` and sets `Some(value.into())`
/// - `strings field;` takes any iterable of `impl Into<String>` and sets `Some(Vec<String>)`
/// - `value field: Type;` takes `Type` and sets `Some(value)`
macro_rules! setters {
    ($($(#[$attr:meta])* $kind:ident $field:ident $(: $ty:ty)?;)*) => {
        $(setters!(@setter $(#[$attr])* $kind $field $(: $ty)?);)*
    };
    (@setter $(#[$attr:meta])* string $field:ident) => {
        $(#[$attr])*
        #[must_use]
        pub fn $field(mut self, value: impl Into<String>) -> Self {
            self.$field = Some(value.into());
            self
        }
    };
    (@setter $(#[$attr:meta])* strings $field:ident) => {
        $(#[$attr])*
        #[must_use]
        pub fn $field<I, S>(mut self, values: I) -> Self
        where
            I: IntoIterator<Item = S>,
            S: Into<String>,
        {
            self.$field = Some(values.into_iter().map(Into::into).collect());
            self
        }
    };
    (@setter $(#[$attr:meta])* value $field:ident: $ty:ty) => {
        $(#[$attr])*
        #[must_use]
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = Some(value);
            self
        }
    };
}

pub(crate) use setters;
