use miette::Diagnostic;
use sili_source::span::HasSpan;
use thiserror::Error;

#[derive(Debug, Diagnostic, Error, Clone)]
#[error(
    "{name}
Too many decimal points"
)]
#[diagnostic(
    severity(Error),
    code("E0003"),
    help("Decimal number must have only one point")
)]
pub struct TooManyDecimalPoints {
    pub name: String,
    #[label("Here")]
    pub at: (usize, usize),
}
impl HasSpan for TooManyDecimalPoints {
    fn span(&self) -> sili_source::span::Span {
        self.at.into()
    }
}
