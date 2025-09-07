use ariadne::Cache;

use crate::span::Spanned;

#[derive(Debug, Hash, PartialEq, Eq)]
pub struct Source {
    content: String,
    id: String,
}

impl Source {
    #[must_use]
    #[inline]
    pub fn new(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            id: id.into(),
        }
    }
    #[must_use]
    #[inline]
    pub fn content(&self) -> &str {
        &self.content
    }
    #[must_use]
    #[inline]
    pub fn id(&self) -> &str {
        &self.id
    }
}
