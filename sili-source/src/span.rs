use std::range::{self, Range};

use crate::source::Source;

pub type Span = Range<usize>;
pub struct Spanned<'a> {
    pub(crate) span: Span,
    pub(crate) source: &'a Source,
}
impl<'a> Spanned<'a> {
    #[inline]
    #[must_use]
    pub fn new(span: &impl HasSpan, source: &'a Source) -> Self {
        Self {
            span: span.span(),
            source,
        }
    }
}

impl HasSpan for Span {
    fn span(&self) -> Span {
        *self
    }
}
pub trait SpanUtils: HasSpan {
    fn expand(&self, to: &impl HasSpan) -> Span {
        range::Range::from(self.span().start..to.span().end)
    }
}
impl SpanUtils for Span {}

pub trait HasSpan {
    fn span(&self) -> Span;
}

impl<T: HasSpan> HasSpan for [T] {
    #[inline]
    fn span(&self) -> Span {
        self.first()
            .map_or_else(Span::default, HasSpan::span)
            .expand(&self.last().map_or_else(Span::default, HasSpan::span))
    }
}
