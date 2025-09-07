use sili_source::span::{HasSpan, Span};

use crate::diagnostics::{errors::Error, notes::Note, warnings::Warning};

pub mod errors;
pub mod notes;
pub mod warnings;
#[derive(Debug)]
pub enum Diagnostic {
    Error(Error),
    Note(Note),
    Warning(Warning),
}

impl HasSpan for Diagnostic {
    fn span(&self) -> Span {
        match self {
            Self::Error(err) => err.span(),
            Self::Note(note) => note.span(),
            Self::Warning(warn) => warn.span(),
        }
    }
}
