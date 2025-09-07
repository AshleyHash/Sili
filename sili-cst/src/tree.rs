use std::{fmt::Debug, ops::Range};

use crate::utils::ID;
use sili_lexer::tokens::Token;
use sili_source::span::{HasSpan, Span, SpanUtils};
#[derive(Debug, Clone)]
pub struct LiteralToken<D: Debug> {
    pub token: Token,
    pub data: D,
    pub boundless: Vec<Token>,
}
impl<D: Debug> HasSpan for LiteralToken<D> {
    fn span(&self) -> Span {
        self.token.span()
    }
}
#[derive(Debug)]
pub struct Binary {
    pub left: Expr,
    pub op: LiteralToken<()>,
    pub right: Expr,
}
impl HasSpan for Binary {
    fn span(&self) -> Span {
        self.left
            .span()
            .expand(&self.op.span().expand(&self.right.span()))
    }
}
#[derive(Debug)]
pub enum Expr {
    LiteralString(LiteralToken<()>),
    LiteralInteger(LiteralToken<String>),
    LiteralDecimal(LiteralToken<String>),
    LiteralIdentifier(LiteralToken<()>),
    Diagnostic(LiteralToken<Range<ID>>),
    Binary(Box<Binary>),
}
impl HasSpan for Expr {
    fn span(&self) -> Span {
        match self {
            Self::Diagnostic(di) => di.span(),
            Self::Binary(bi) => bi.span(),
            Self::LiteralInteger(lit) | Self::LiteralDecimal(lit) => lit.span(),
            Self::LiteralIdentifier(lit) | Self::LiteralString(lit) => lit.span(),
        }
    }
}
#[derive(Debug)]
pub enum Stmt {
    Expr(Expr),
    Diagnostic(LiteralToken<Range<ID>>),
}
impl HasSpan for Stmt {
    fn span(&self) -> Span {
        match self {
            Self::Expr(expr) => expr.span(),
            Self::Diagnostic(di) => di.span(),
        }
    }
}
