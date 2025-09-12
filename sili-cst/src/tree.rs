use std::fmt::Debug;

use sili_lexer::tokens::Token;
use sili_source::span::{HasSpan, Span, SpanUtils};
pub trait HasComment: HasSpan {
    fn comment(&self) -> LiteralToken<String>;
}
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
    LiteralToken(LiteralToken<()>),
    LiteralString(LiteralToken<()>),
    LiteralInteger(LiteralToken<String>),
    LiteralDecimal(LiteralToken<String>),
    LiteralIdentifier(LiteralToken<()>),
    Diagnostic(Span),
    Binary(Box<Binary>),
    Tuple(Vec<Expr>),
    Block(Vec<Stmt>),
}
impl HasSpan for Expr {
    fn span(&self) -> Span {
        match self {
            Self::Diagnostic(di) => di.span(),
            Self::Binary(bi) => bi.span(),
            Self::LiteralInteger(lit) | Self::LiteralDecimal(lit) => lit.span(),
            Self::LiteralIdentifier(lit) | Self::LiteralString(lit) | Self::LiteralToken(lit) => {
                lit.span()
            }
            Self::Tuple(pa) => pa.span(),
            Self::Block(block) => block.span(),
        }
    }
}
#[derive(Debug)]
pub enum Stmt {
    Expr(Expr),
    Diagnostic(Span),
}
impl HasSpan for Stmt {
    fn span(&self) -> Span {
        match self {
            Self::Expr(expr) => expr.span(),
            Self::Diagnostic(di) => di.span(),
        }
    }
}
