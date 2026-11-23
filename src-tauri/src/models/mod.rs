//! Domain models shared by repositories, services and the Tauri command layer.

/// Declares a string-backed enum that serialises to / parses from fixed snake_case values.
macro_rules! string_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum $name {
            $( #[serde(rename = $text)] $variant ),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(&self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }
        }

        impl std::str::FromStr for $name {
            type Err = crate::errors::AppError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($text => Ok($name::$variant),)+
                    other => Err(crate::errors::AppError::Validation(
                        format!("Unknown {} '{}'", stringify!($name), other),
                    )),
                }
            }
        }
    };
}
pub(crate) use string_enum;

pub mod activity;
pub mod analytics;
pub mod data;
pub mod project;
pub mod task;
pub mod taxonomy;
