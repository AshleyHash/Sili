use std::{iter::Peekable, str::Chars};

use sili_source::{source::Source, span::Span};

use crate::tokens::{Token, TokenKind};
#[derive(Debug)]
pub struct Lexer {
    chars: Peekable<Chars<'static>>,
    pos: usize,
}
impl Iterator for Lexer {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        self.chars
            .next()
            .map(|symbol| match symbol {
                'a'..='z' | 'A'..='Z' | '_' => self.identify(),
                '0'..='9' => self.number(),
                '"' => self.string(),
                '.' if self.chars.next_if_eq(&'.').is_some() => {
                    if self.chars.next_if_eq(&'=').is_some() {
                        Token::new(TokenKind::RangeBoundless, Span::new(self.pos, 3))
                    } else {
                        Token::new(TokenKind::Range, Span::new(self.pos, 2))
                    }
                }
                '.' => Token::new(TokenKind::Point, Span::new(self.pos, 1)),
                '=' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::Eq, Span::new(self.pos, 2))
                }
                '=' => Token::new(TokenKind::Assing, Span::new(self.pos, 1)),
                '+' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::AddEq, Span::new(self.pos, 2))
                }
                '+' => Token::new(TokenKind::Add, Span::new(self.pos, 1)),
                '-' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::SubEq, Span::new(self.pos, 2))
                }
                '-' => Token::new(TokenKind::Sub, Span::new(self.pos, 1)),
                '*' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::MulEq, Span::new(self.pos, 2))
                }
                '*' => Token::new(TokenKind::Mul, Span::new(self.pos, 1)),
                '/' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::DivEq, Span::new(self.pos, 2))
                }
                '/' => Token::new(TokenKind::Div, Span::new(self.pos, 1)),
                '%' if self.chars.next_if_eq(&'=').is_some() => {
                    Token::new(TokenKind::RemainderEq, Span::new(self.pos, 2))
                }
                '%' => Token::new(TokenKind::Remainder, Span::new(self.pos, 1)),
                ' ' => Token::new(TokenKind::Whitespace, Span::new(self.pos, 1)),
                '\n' => Token::new(TokenKind::EndLine, Span::new(self.pos, 1)),
                '(' => Token::new(TokenKind::ParentOpen, Span::new(self.pos, 1)),
                ')' => Token::new(TokenKind::ParentClose, Span::new(self.pos, 1)),
                '[' => Token::new(TokenKind::BracketOpen, Span::new(self.pos, 1)),
                ']' => Token::new(TokenKind::BracketClose, Span::new(self.pos, 1)),
                '{' => Token::new(TokenKind::BraceOpen, Span::new(self.pos, 1)),
                '}' => Token::new(TokenKind::BraceClose, Span::new(self.pos, 1)),
                symbol => Token::new(TokenKind::Unknow, Span::new(self.pos, symbol.len_utf8())),
            })
            .inspect(|token| {
                self.pos += token.span.length;
            })
    }
}
impl Lexer {
    #[must_use]
    fn identify(&mut self) -> Token {
        let mut length = 1;
        while self
            .chars
            .next_if(|c| c.is_ascii_alphanumeric() || c == &'_')
            .is_some()
        {
            length += 1;
        }
        Token::new(TokenKind::Identifier, Span::new(self.pos, length))
    }
    #[must_use]
    fn number(&mut self) -> Token {
        let mut length = 1;
        while self
            .chars
            .next_if(|c| c.is_ascii_digit() || c == &'.' || c == &'_')
            .is_some()
        {
            length += 1;
        }
        Token::new(TokenKind::Number, Span::new(self.pos, length))
    }
    #[must_use]
    fn string(&mut self) -> Token {
        let mut length = 2;
        while let Some(c) = self.chars.next_if(|c| c != &'"') {
            length += c.len_utf8();
        }
        self.chars.next();
        Token::new(TokenKind::String, Span::new(self.pos, length))
    }
    #[must_use]
    pub fn new(source: &'static Source) -> Self {
        Self {
            chars: source.content().chars().peekable(),
            pos: 0,
        }
    }
}
