use crate::span::HasSpan;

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
    #[inline]
    #[must_use]
    pub fn value(&self, span: &impl HasSpan) -> impl AsRef<str> {
        &self.content[span.span()]
    }
    #[must_use]
    #[inline]
    pub fn id(&self) -> &str {
        &self.id
    }
}
