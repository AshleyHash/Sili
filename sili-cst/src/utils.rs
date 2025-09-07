use sili_lexer::tokens::{Token, TokenKind};
use sili_source::source::Source;

pub const EOF: &str = "End of code";
pub const EXPR: &str = "Expression";
pub const STMT: &str = "Statement";
pub const NUMBER: &str = "Number";
pub type ID = usize;
pub trait IsKeyword {
    fn is_keyword(&self, source: &Source) -> bool;
}
impl IsKeyword for Token {
    fn is_keyword(&self, source: &Source) -> bool {
        matches!(self.value(source), "mod")
    }
}

pub trait IsIdentifier {
    fn is_identifier(&self, source: &Source) -> bool;
}
impl IsIdentifier for Token {
    fn is_identifier(&self, source: &Source) -> bool {
        self.kind == TokenKind::Identifier && !self.is_keyword(source)
    }
}
pub trait IsBinaryOperator {
    fn is_binary_operator(&self) -> bool;
}
impl IsBinaryOperator for Token {
    fn is_binary_operator(&self) -> bool {
        matches!(
            self.kind,
            TokenKind::Add
                | TokenKind::Sub
                | TokenKind::Mul
                | TokenKind::Div
                | TokenKind::Remainder
        )
    }
}
#[macro_export]
macro_rules! convert_range {
    ($range:expr) => {
        $range.start..$range.end
    };
}
