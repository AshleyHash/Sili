use std::iter::Peekable;

use ariadne::{Label, Report, ReportKind};
use sili_lexer::{lexer::Lexer, tokens::TokenKind};
use sili_source::{
    source::Source,
    span::{HasSpan, Spanned},
};

use crate::{
    arena::Arena,
    convert_range,
    tree::{Binary, Expr, LiteralToken, Stmt},
    utils::{EXPR, IsBinaryOperator, IsIdentifier},
};
#[derive(Debug)]
pub struct Parser<'parser> {
    arena: Arena<'parser>,
    lexer: Peekable<Lexer<'parser>>,
    actual_node_token: Option<LiteralToken<()>>,
    source: &'parser Source,
}
impl<'parser> Parser<'parser> {
    #[must_use]
    #[inline]
    pub fn new(lexer: Lexer<'parser>, source: &'parser Source) -> Self {
        let mut parser = Self {
            arena: Arena::new(),
            source,
            lexer: lexer.peekable(),
            actual_node_token: None,
        };
        parser.next_node_token();
        parser
    }
    #[must_use]
    #[inline]
    pub fn parse(lexer: Lexer<'parser>, source: &'parser Source) -> Arena<'parser> {
        Self::new(lexer, source).parse_all()
    }
    #[inline]
    fn next_node_token(&mut self) {
        let Some(token) = self.lexer.next() else {
            self.actual_node_token = None;

            return;
        };
        let mut boundless = Vec::new();
        while let Some(garbage) = self
            .lexer
            .next_if(|token| matches!(token.kind, TokenKind::Whitespace | TokenKind::EndLine))
        {
            boundless.push(garbage);
        }
        self.actual_node_token = Some(LiteralToken {
            token,
            data: (),
            boundless,
        });
    }
    #[must_use]
    #[inline]
    fn binary_expr(&mut self, left: Expr) -> Option<Expr> {
        let op = self.actual_node_token.take()?;
        self.next_node_token();
        if let Some(right) = self.expr() {
            Some(Expr::Binary(Box::new(Binary { left, op, right })))
        } else {
            self.arena.push_diagnostic(
                Report::build(
                    ReportKind::Error,
                    (self.source.id(), convert_range!(op.span())),
                )
                .with_label(
                    Label::new((self.source.id(), convert_range!(op.span()))).with_message(
                        format!("Expected '{EXPR}' after: '{}'", op.token.value(self.source)),
                    ),
                )
                .finish(),
            );
            Some(Expr::Binary(Box::new(Binary {
                op: op.clone(), // TODO: kill this '.clone()' in the 1.0.0
                right: Expr::Diagnostic(LiteralToken {
                    token: op.token,
                    data: self.arena.last_id()..self.arena.last_id(),
                    boundless: op.boundless,
                }),
                left,
            })))
        }
    }

    fn expr(&mut self) -> Option<Expr> {
        let token = self.actual_node_token.as_ref()?;
        let lite = match token.token.kind {
            TokenKind::Identifier if token.token.is_identifier(self.source) => {
                let token = self.actual_node_token.take()?;
                self.next_node_token();
                Expr::LiteralIdentifier(LiteralToken {
                    token: token.token,
                    data: (),
                    boundless: token.boundless,
                })
            }
            _ => {
                let token = self.actual_node_token.take()?;
                self.next_node_token();
                self.arena.push_diagnostic(
                    Report::build(
                        ReportKind::Error,
                        (self.source.id(), convert_range!(token.span())),
                    )
                    .with_label(
                        Label::new((self.source.id(), convert_range!(token.span()))).with_message(
                            format!("Unexpected token '{:?}'", token.token.value(self.source)),
                        ),
                    )
                    .finish(),
                );
                Expr::Diagnostic(LiteralToken {
                    token: token.token,
                    data: self.arena.last_id()..self.arena.last_id(),
                    boundless: token.boundless,
                })
            }
        };
        if let Some(op) = self.actual_node_token.as_ref()
            && op.token.is_binary_operator()
        {
            self.binary_expr(lite)
        } else {
            Some(lite)
        }
    }

    #[must_use]
    #[inline]
    pub fn parse_all(mut self) -> Arena<'parser> {
        while let Some(stmt) = self.stmt() {
            () = self.arena.push(stmt);
        }
        self.arena
    }
    fn stmt(&mut self) -> Option<Stmt> {
        match self.actual_node_token.as_ref()? {
            _ => self.expr().map(Stmt::Expr),
        }
    }
    #[must_use]
    #[inline]
    pub const fn arena_ref(&self) -> &Arena {
        &self.arena
    }
    #[must_use]
    #[inline]
    pub fn arena_owned(self) -> Arena<'parser> {
        self.arena
    }
}
