use std::{iter::Peekable, str::Chars};

use sili_source::source::Source;

use crate::{
    token,
    tokens::{Token, TokenKind},
};

#[derive(Debug)]
pub struct Lexer<'lex> {
    chars: Peekable<Chars<'lex>>,
    source: &'lex Source,
    pos: usize,
}
impl Iterator for Lexer<'_> {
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
                        token!(RangeBoundless, self.pos..3)
                    } else {
                        token!(Range, self.pos..2)
                    }
                }
                '.' => token!(Point, self.pos..1),
                '=' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(Eq, self.pos..2)
                }
                '=' => token!(Assing, self.pos..1),
                '+' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(AddEq, self.pos..2)
                }
                '+' => token!(Add, self.pos..1),
                '-' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(SubEq, self.pos..3)
                }
                '-' => token!(Sub, self.pos..1),
                '*' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(MulEq, self.pos..2)
                }
                '*' => token!(Mul, self.pos..1),
                '/' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(DivEq, self.pos..2)
                }
                '/' => token!(Div, self.pos..1),
                '%' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(RemainderEq, self.pos..2)
                }
                '%' => token!(Remainder, self.pos..1),
                ' ' => token!(Whitespace, self.pos..1),
                '\n' => token!(EndLine, self.pos..1),
                '(' => token!(ParentOpen, self.pos..1),
                ')' => token!(ParentClose, self.pos..1),
                '[' => token!(BracketOpen, self.pos..1),
                ']' => token!(BracketClose, self.pos..1),
                '{' => token!(BraceOpen, self.pos..1),
                '}' => token!(BraceClose, self.pos..1),
                symbol => token!(Unknow, self.pos..symbol.len_utf8()),
            })
            .inspect(|token| {
                self.pos = token.span.end;

                //println!("{}", &self.source.content()[token.span]);
            })
    }
}
impl<'lex> Lexer<'lex> {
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
        token!(Identifier, self.pos..length)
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
        token!(Number, self.pos..length)
    }
    #[must_use]
    fn string(&mut self) -> Token {
        let mut length = 2;
        while let Some(c) = self.chars.next_if(|c| c != &'"') {
            length += c.len_utf8();
        }
        self.chars.next();
        token!(String, self.pos..length)
    }
    #[must_use]
    pub fn new(source: &'lex Source) -> Self {
        Self {
            chars: source.content().chars().peekable(),
            pos: 0,
            source,
        }
    }
}
