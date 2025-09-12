use std::{iter::Peekable, range::Range};

use sili_lexer::{lexer::Lexer, tokens::TokenKind};
use sili_source::{
    source::Source,
    span::{HasSpan, SpanUtils},
};

use crate::{
    arena::Arena,
    tree::{Binary, Expr, LiteralToken, Stmt},
    unclosed_block_error, unclosed_parent_error, unexpected_expected_error,
    utils::{BRACE_CLOSE, COMMA, EOF, EXPR, IsBinaryOperator, IsIdentifier, PARENT_CLOSE},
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
    pub fn new(lexer: Lexer<'parser>) -> Self {
        let mut parser = Self {
            arena: Arena::default(),
            source: lexer.source(),
            lexer: lexer.peekable(),
            actual_node_token: None,
        };
        parser.next_node_token();
        parser
    }
    #[must_use]
    #[inline]
    pub fn parse(lexer: Lexer<'parser>) -> Arena<'parser> {
        Self::new(lexer).parse_all()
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
    fn tuple(&mut self) -> Option<Expr> {
        let mut tuple = Vec::new();
        let open = self.actual_node_token.take()?;
        tuple.push(Expr::LiteralToken(open.clone()));
        self.next_node_token();
        let mut has_comma = false;
        let mut start = true;
        while let Some(expr) = self.expr() {
            if !has_comma && !start {
                self.arena.push_diagnostic(unexpected_expected_error!(
                    self.source,
                    &expr,
                    self.source.value(&expr).as_ref(),
                    COMMA
                ));
                tuple.push(Expr::Diagnostic(Range::from(
                    self.arena.last_id()..self.arena.last_id(),
                )));
            }
            tuple.push(expr);
            has_comma = self
                .actual_node_token
                .as_ref()
                .is_some_and(|lit| lit.token.kind == TokenKind::Comma);
            if has_comma {
                self.next_node_token();
            }
            if self
                .actual_node_token
                .as_ref()
                .is_some_and(|lit| lit.token.kind == TokenKind::ParentClose)
                && !has_comma
            {
                tuple.push(Expr::LiteralToken(self.actual_node_token.take()?));
                self.next_node_token();
                break;
            }
            if start {
                start = false;
            }
        }
        if let Some(last) = tuple.last() {
            match last {
                Expr::LiteralToken(token) if token.token.kind == TokenKind::ParentClose => {}
                last => {
                    self.arena
                        .push_diagnostic(unclosed_parent_error!(self.source, &open, &last));
                    tuple.push(Expr::Diagnostic(Range::from(
                        self.arena.last_id()..self.arena.last_id(),
                    )));
                }
            }
        } else {
            self.arena
                .push_diagnostic(unclosed_block_error!(self.source, &open, &open));
            tuple.push(Expr::Diagnostic(Range::from(
                self.arena.last_id()..self.arena.last_id(),
            )));
        }
        Some(Expr::Tuple(tuple))
    }
    fn block(&mut self) -> Option<Expr> {
        let mut block = Vec::new();
        let open = self.actual_node_token.take()?;
        block.push(Stmt::Expr(Expr::LiteralToken(open.clone())));
        self.next_node_token();
        while let Some(stmt) = self.stmt() {
            if self
                .actual_node_token
                .as_ref()
                .is_some_and(|lit| lit.token.kind == TokenKind::BraceClose)
            {
                block.push(Stmt::Expr(Expr::LiteralToken(
                    self.actual_node_token.take()?,
                )));
                self.next_node_token();
                break;
            }
            block.push(stmt);
        }
        if let Some(last) = block.last() {
            match last {
                Stmt::Expr(Expr::LiteralToken(token))
                    if token.token.kind == TokenKind::BraceClose => {}
                last => {
                    self.arena
                        .push_diagnostic(unclosed_block_error!(self.source, &open, &last));
                    block.push(Stmt::Expr(Expr::Diagnostic(Range::from(
                        self.arena.last_id()..self.arena.last_id(),
                    ))));
                }
            }
        } else {
            self.arena
                .push_diagnostic(unclosed_block_error!(self.source, &open, &open));
            block.push(Stmt::Expr(Expr::Diagnostic(Range::from(
                self.arena.last_id()..self.arena.last_id(),
            ))));
        }
        Some(Expr::Block(block))
    }
    #[must_use]
    #[inline]
    fn binary_expr(&mut self, left: Expr) -> Option<Expr> {
        let op = self.actual_node_token.take()?;
        self.next_node_token();
        if let Some(right) = self.expr() {
            Some(Expr::Binary(Box::new(Binary { left, op, right })))
        } else {
            self.arena
                .push_diagnostic(unexpected_expected_error!(self.source, &op, EOF, EXPR));
            Some(Expr::Diagnostic(Range::from(
                self.arena.last_id()..self.arena.last_id(),
            )))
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
            TokenKind::BraceOpen => self.block()?,
            TokenKind::ParentOpen => self.tuple()?,

            _ => {
                let token = self.actual_node_token.take()?;
                self.next_node_token();
                self.arena.push_diagnostic(unexpected_expected_error!(
                    self.source,
                    &token,
                    self.source.value(&token).as_ref(),
                    EXPR
                ));
                Expr::Diagnostic(Range::from(self.arena.last_id()..self.arena.last_id()))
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
    pub const fn arena_ref(&self) -> &Arena<'parser> {
        &self.arena
    }
    #[must_use]
    #[inline]
    pub fn arena_owned(self) -> Arena<'parser> {
        self.arena
    }
}
