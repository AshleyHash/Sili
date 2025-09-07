use sili_source::{
    source::Source,
    span::{HasSpan, Span},
};
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    #[must_use]
    #[inline]
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
    #[must_use]
    #[inline]
    pub fn value<'a>(&self, source: &'a Source) -> &'a str {
        &source.content()[self.span.offset..self.span.offset + self.span.length]
    }
}
impl HasSpan for Token {
    fn span(&self) -> Span {
        self.span
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TokenKind {
    Identifier,
    String,
    Number,
    Range,
    RangeBoundless,
    Add,
    AddEq,
    Sub,
    SubEq,
    Mul,
    MulEq,
    Div,
    DivEq,
    Remainder,
    RemainderEq,
    Eq,
    Assing,
    Greater,
    GreaterEq,
    Less,
    LessEq,
    ParentOpen,
    ParentClose,
    BracketOpen,
    BracketClose,
    BraceOpen,
    BraceClose,
    Unknow,
    Whitespace,
    EndLine,
    Comment,
    Point,
}
