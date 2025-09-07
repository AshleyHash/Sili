use miette::Diagnostic;
use sili_source::span::HasSpan;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error, Clone)]
#[error(
    "Source: {name}
Unexpected '{unexpected}'"
)]
#[diagnostic(severity(Error), code("E0002"))]
pub struct Unexpected {
    pub unexpected: String,
    pub name: String,
    #[label("Here")]
    pub at: (usize, usize),
}
impl HasSpan for Unexpected {
    fn span(&self) -> sili_source::span::Span {
        self.at.into()
    }
}
