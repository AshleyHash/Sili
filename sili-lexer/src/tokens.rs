use sili_source::span::{HasSpan, Span};
#[macro_export]
macro_rules! token {
    ($kind:ident,$span:expr) => {{
        use std::range::Range;

        Token::new(
            TokenKind::$kind,
            Range::from($span.start..$span.start + $span.end),
        )
    }};
}
#[derive(Debug, Clone, PartialEq, Eq)]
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
    Comma,
    Comment,
    Point,
}
