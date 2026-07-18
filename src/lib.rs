use derive_where::derive_where;
use smol_str::SmolStr;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

#[cfg(feature = "bevy_reflect")]
use bevy_reflect::{ReflectDeserialize, ReflectSerialize};

pub use std::str::FromStr;

/// An ID consisting of a namespace and path portion, with a colon as separator.
/// ```rust
/// use namespaced_id::*;
///
/// pub struct Item;
/// pub type ItemId = NamespacedId<Item>;
///
/// let id = ItemId::from_str("namespace:path").unwrap();
/// ```
/// The generic argument `T` (which defaults to unit, `()`) can be used to separate different ID types.
/// This way, you can never accidentally pass an `ItemId` to a function that expects an `EntityId`,
/// or vice versa.
///
/// There are also methods to convert to/from different ID types ([`convert_from`](Self::convert_from) & [`convert_to`](Self::convert_to)),
/// and unit IDs ([`from_unit`](Self::from_unit) & [`into_unit`](Self::into_unit)).
#[derive_where(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(
    feature = "bevy_reflect",
    derive(bevy_reflect::Reflect),
    reflect(opaque),
    reflect(where T: Send + Sync + 'static),
)]
#[cfg_attr(
    all(feature = "serde", feature = "bevy_reflect"),
    reflect(Serialize, Deserialize)
)]
pub struct NamespacedId<T = ()> {
    namespace: SmolStr,
    path: SmolStr,
    marker: PhantomData<T>,
}

impl<T> NamespacedId<T> {
    /// Creates a new namespaced ID from its namespace and path portions.
    pub fn new(namespace: &str, path: &str) -> Result<Self, NamespacedIdError> {
        if namespace.is_empty() {
            return Err(NamespacedIdError::MissingNamespace);
        }
        if path.is_empty() {
            return Err(NamespacedIdError::MissingPath);
        }

        if namespace.contains(|c: char| c.is_whitespace())
            || path.contains(|c: char| c.is_whitespace())
        {
            return Err(NamespacedIdError::ContainsWhitespace);
        }

        if namespace.contains(':') || path.contains(':') {
            return Err(NamespacedIdError::MultipleColon);
        }

        Ok(Self {
            namespace: namespace.into(),
            path: path.into(),
            marker: PhantomData,
        })
    }

    /// Converts from a namespace of type `V` to one of type `T`.
    /// Also see [`convert_to`](Self::convert_to) and [`from_unit`](Self::from_unit).
    pub fn convert_from<V>(other: NamespacedId<V>) -> Self {
        Self {
            namespace: other.namespace,
            path: other.path,
            marker: PhantomData,
        }
    }

    /// Converts a namespace of type `T` into one of type `V`.
    /// Also see [`convert_from`](Self::convert_from) and [`into_unit`](Self::into_unit).
    pub fn convert_to<V>(self) -> NamespacedId<V> {
        NamespacedId::<V>::convert_from(self)
    }

    /// Converts from a namespace of unit type to one of type `T`.
    /// Same as [`convert_from::<()>`](Self::convert_from).
    /// Also see [`into_unit`](Self::into_unit).
    pub fn from_unit(unit: NamespacedId<()>) -> Self {
        Self::convert_from(unit)
    }

    /// Converts a namespace of type `T` to one of unit type.
    /// Same as [`convert_to::<()>`](Self::convert_to).
    /// Also see [`from_unit`](Self::from_unit).
    pub fn into_unit(self) -> NamespacedId<()> {
        self.convert_to()
    }

    /// Returns the namespace portion of the ID.
    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    /// Returns the path portion of the ID.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Splits the namespaced ID into the namespace and path portions.
    pub fn parts(&self) -> (&str, &str) {
        (&self.namespace, &self.path)
    }
}

#[cfg(feature = "serde")]
impl<'de, T> serde::Deserialize<'de> for NamespacedId<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "serde")]
impl<T> serde::Serialize for NamespacedId<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<T> Display for NamespacedId<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

impl<T> FromStr for NamespacedId<T> {
    type Err = NamespacedIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (namespace, id) = s.split_once(':').ok_or(NamespacedIdError::MissingColon)?;

        Self::new(namespace, id)
    }
}

// Helps with creation of IDs without specifying generic args.
impl NamespacedId<()> {
    pub fn from_str(s: &str) -> Result<Self, NamespacedIdError> {
        s.parse()
    }
}

/// The error type which is returned from creating a [`NamespacedId`].
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum NamespacedIdError {
    ContainsWhitespace,
    MissingColon,
    MultipleColon,
    MissingNamespace,
    MissingPath,
}

impl Display for NamespacedIdError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            NamespacedIdError::ContainsWhitespace => {
                write!(f, "Namespaced IDs cannot contain whitespace")
            }
            NamespacedIdError::MissingColon => write!(f, "Namespaced ID is missing colon"),
            NamespacedIdError::MultipleColon => write!(f, "Namespaced ID can only have one colon"),
            NamespacedIdError::MissingNamespace => {
                write!(f, "Namespaced ID is missing namespace portion")
            }
            NamespacedIdError::MissingPath => {
                write!(f, "Namespaced ID is missing path portion")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        assert_eq!(
            NamespacedId::<()>::new("core", "item_name"),
            Ok(NamespacedId {
                namespace: "core".into(),
                path: "item_name".into(),
                marker: PhantomData,
            })
        );
    }

    #[test]
    fn new_empty() {
        assert_eq!(
            NamespacedId::<()>::new("", "item_name"),
            Err(NamespacedIdError::MissingNamespace)
        );
        assert_eq!(
            NamespacedId::<()>::new("name_space", ""),
            Err(NamespacedIdError::MissingPath)
        );
    }

    #[test]
    fn new_whitespace() {
        assert_eq!(
            NamespacedId::<()>::new("name space", "item_name"),
            Err(NamespacedIdError::ContainsWhitespace)
        );
        assert_eq!(
            NamespacedId::<()>::new("name_space", "item name"),
            Err(NamespacedIdError::ContainsWhitespace)
        );
    }

    #[test]
    fn new_extra_colon() {
        assert_eq!(
            NamespacedId::<()>::new("name:space", "item_name"),
            Err(NamespacedIdError::MultipleColon)
        );
        assert_eq!(
            NamespacedId::<()>::new("name_space", "item:name"),
            Err(NamespacedIdError::MultipleColon)
        );
    }

    #[test]
    fn from_str() {
        assert_eq!(
            NamespacedId::<()>::from_str("core:item_name"),
            Ok(NamespacedId {
                namespace: "core".into(),
                path: "item_name".into(),
                marker: PhantomData,
            })
        );
    }

    #[test]
    fn from_str_missing_colon() {
        assert_eq!(
            NamespacedId::<()>::from_str("item_name"),
            Err(NamespacedIdError::MissingColon)
        );
    }
}
