use sili_source::span::{HasSpan, Span};
#[derive(Debug)]
pub enum Note {}
impl HasSpan for Note {
    fn span(&self) -> Span {
        todo!()
    }
}
