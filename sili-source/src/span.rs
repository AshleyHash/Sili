use std::range::Range;

pub type Span = Range<usize>;

impl HasSpan for Span {
    #[inline]
    fn span(&self) -> Span {
        *self
    }
}
pub trait SpanUtils: HasSpan {
    #[inline]
    #[must_use]
    fn expand(&self, to: &impl HasSpan) -> Span {
        Range::from(self.span().start..to.span().end)
    }
    #[inline]
    #[must_use]
    fn to_ops_range(&self) -> std::ops::Range<usize> {
        self.span().start..self.span().end
    }
}
impl SpanUtils for Span {}

pub trait HasSpan {
    #[must_use]
    fn span(&self) -> Span;
}

impl<T: HasSpan> HasSpan for [T] {
    #[inline]
    fn span(&self) -> Span {
        let first = self.first().map_or_else(Span::default, HasSpan::span);
        let last = &self.last().map_or_else(|| first, HasSpan::span);
        first.expand(last)
    }
}
