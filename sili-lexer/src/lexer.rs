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
    i: usize,
}
impl Iterator for Lexer<'_> {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        self.chars
            .next()
            .map(|symbol| match symbol {
                '/' if self.chars.next_if_eq(&'/').is_some() => self.simple_comment(),
                '/' if self.chars.next_if_eq(&'*').is_some() => self.multiline_comment(),
                'a'..='z' | 'A'..='Z' | '_' => self.identify(),
                '0'..='9' => self.number(),
                '"' => self.string(),
                '.' if self.chars.next_if_eq(&'.').is_some() => {
                    if self.chars.next_if_eq(&'=').is_some() {
                        token!(RangeBoundless, self.i..3)
                    } else {
                        token!(Range, self.i..2)
                    }
                }
                ',' => token!(Comma, self.i..1),
                '.' => token!(Point, self.i..1),
                '=' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(Eq, self.i..2)
                }
                '=' => token!(Assing, self.i..1),
                '+' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(AddEq, self.i..2)
                }
                '+' => token!(Add, self.i..1),
                '-' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(SubEq, self.i..3)
                }
                '-' => token!(Sub, self.i..1),
                '*' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(MulEq, self.i..2)
                }
                '*' => token!(Mul, self.i..1),
                '/' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(DivEq, self.i..2)
                }
                '/' => token!(Div, self.i..1),
                '%' if self.chars.next_if_eq(&'=').is_some() => {
                    token!(RemainderEq, self.i..2)
                }
                '%' => token!(Remainder, self.i..1),
                ' ' => token!(Whitespace, self.i..1),
                '\n' => token!(EndLine, self.i..1),
                '(' => token!(ParentOpen, self.i..1),
                ')' => token!(ParentClose, self.i..1),
                '[' => token!(BracketOpen, self.i..1),
                ']' => token!(BracketClose, self.i..1),
                '{' => token!(BraceOpen, self.i..1),
                '}' => token!(BraceClose, self.i..1),
                symbol => token!(Unknow, self.i..symbol.len_utf8()),
            })
            .inspect(|token| {
                self.i = token.span.end;
            })
    }
}
impl<'lex> Lexer<'lex> {
    #[must_use]
    #[inline]
    fn identify(&mut self) -> Token {
        let mut length = 1;
        while self
            .chars
            .next_if(|c| c.is_ascii_alphanumeric() || c == &'_')
            .is_some()
        {
            length += 1;
        }
        token!(Identifier, self.i..length)
    }
    #[must_use]
    #[inline]
    fn number(&mut self) -> Token {
        let mut length = 1;
        while self
            .chars
            .next_if(|c| c.is_ascii_digit() || c == &'.' || c == &'_')
            .is_some()
        {
            length += 1;
        }
        token!(Number, self.i..length)
    }
    #[must_use]
    #[inline]
    fn simple_comment(&mut self) -> Token {
        let mut length = 2;
        for c in self.chars.by_ref() {
            length += c.len_utf8();
            if c == '\n' {
                break;
            }
        }
        token!(Comment, self.i..length)
    }
    #[must_use]
    #[inline]
    fn multiline_comment(&mut self) -> Token {
        let mut length = 2;
        loop {
            if let Some(&uno) = self.chars.peek() {
                self.chars.next();
                length += uno.len_utf8();
                if let Some(&dos) = self.chars.peek() {
                    self.chars.next();
                    length += dos.len_utf8();
                    if uno == '*' && dos == '/' {
                        break;
                    }
                }
            }
        }

        token!(Comment, self.i..length)
    }
    #[must_use]
    #[inline]
    fn string(&mut self) -> Token {
        let mut length = 2;
        while let Some(c) = self.chars.next_if(|c| c != &'"') {
            length += c.len_utf8();
        }
        self.chars.next();
        token!(String, self.i..length)
    }
    #[must_use]
    #[inline]
    pub const fn source(&self) -> &'lex Source {
        self.source
    }
    #[must_use]
    #[inline]
    pub fn new(source: &'lex Source) -> Self {
        Self {
            chars: source.content().chars().peekable(),
            i: 0,
            source,
        }
    }
}
