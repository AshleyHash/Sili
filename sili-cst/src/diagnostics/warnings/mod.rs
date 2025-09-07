use sili_source::span::{HasSpan, Span};
#[derive(Debug)]
pub enum Warning {}
impl HasSpan for Warning {
    fn span(&self) -> Span {
        todo!()
    }
}
