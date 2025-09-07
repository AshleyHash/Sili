use std::path::PathBuf;
#[derive(Debug)]
pub struct Source {
    content: String,
    path: PathBuf,
}
impl Source {
    #[must_use]
    #[inline]
    pub fn new(path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        let path = path.into();
        let content = content.into();
        Self { content, path }
    }
    #[must_use]
    #[inline]
    pub fn content(&self) -> &str {
        &self.content
    }
    #[must_use]
    #[inline]
    pub const fn path(&self) -> &PathBuf {
        &self.path
    }
}
