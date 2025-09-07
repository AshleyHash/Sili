use miette::Diagnostic;
use sili_source::span::HasSpan;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error, Clone)]
#[error(
    "Source: {name}
Expected '{expected}' but found '{found}'"
)]
#[diagnostic(severity(Error), code("E0001"))]
pub struct ExpectedButFound {
    pub found: String,
    pub expected: String,
    pub name: String,
    #[label("Here")]
    pub at: (usize, usize),
    #[help]
    pub help: Option<String>,
}
impl HasSpan for ExpectedButFound {
    fn span(&self) -> sili_source::span::Span {
        self.at.into()
    }
}
