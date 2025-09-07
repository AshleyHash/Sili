use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Span {
    pub offset: usize,
    pub length: usize,
}
impl From<Span> for (usize, usize) {
    fn from(val: Span) -> Self {
        (val.offset, val.length)
    }
}
impl From<(usize, usize)> for Span {
    fn from(val: (usize, usize)) -> Self {
        Self::new(val.0, val.1)
    }
}
impl Span {
    #[must_use]
    #[inline]
    pub const fn new(offset: usize, length: usize) -> Self {
        Self { offset, length }
    }
}
pub trait HasSpan {
    fn span(&self) -> Span;
}
impl<T: HasSpan> HasSpan for [T] {
    #[inline]
    fn span(&self) -> Span {
        self.first().map_or_else(Span::default, HasSpan::span)
            + self.last().map_or_else(Span::default, HasSpan::span)
    }
}
impl Add for Span {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.offset, rhs.offset + rhs.length)
    }
}
