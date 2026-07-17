use smol_str::SmolStr;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

/// An ID consisting of a namespace and path portion, with a colon as separator.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "bevy_reflect", derive(bevy_reflect::Reflect))]
pub struct NamespacedId {
    namespace: SmolStr,
    path: SmolStr,
}

impl NamespacedId {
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
        })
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
impl<'de> serde::Deserialize<'de> for NamespacedId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl Display for NamespacedId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

impl FromStr for NamespacedId {
    type Err = NamespacedIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (namespace, id) = s.split_once(':').ok_or(NamespacedIdError::MissingColon)?;

        Self::new(namespace, id)
    }
}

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
