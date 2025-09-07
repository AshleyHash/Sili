use miette::Diagnostic;
use sili_source::span::{HasSpan, Span};
use thiserror::Error;
pub mod expected_but_found;
pub mod too_many_decimal_points;
pub mod unexpected;
#[derive(Error, Diagnostic, Debug, Clone)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    ExpectadButFound(#[from] expected_but_found::ExpectedButFound),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Unexpected(#[from] unexpected::Unexpected),
    #[error(transparent)]
    #[diagnostic(transparent)]
    TooManyDecimalPoints(#[from] too_many_decimal_points::TooManyDecimalPoints),
}
impl HasSpan for Error {
    fn span(&self) -> Span {
        match self {
            Self::ExpectadButFound(err) => err.span(),
            Self::Unexpected(err) => err.span(),
            Self::TooManyDecimalPoints(err) => err.span(),
        }
    }
}
