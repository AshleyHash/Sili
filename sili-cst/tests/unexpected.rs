use std::sync::OnceLock;

use sili_cst::{arena::ArenaVisitor, parser::Parser};
use sili_lexer::lexer::Lexer;
use sili_source::source::Source;

static SOURCE: OnceLock<Source> = OnceLock::new();
fn setup() -> &'static Source {
    SOURCE.get_or_init(|| Source::new("unexpected.sili", "ñ abc + abc *"))
}
#[test]
fn unexpected_token() {
    _ = Parser::new_with_arena_visitor(
        Lexer::new(setup()),
        setup(),
        ArenaVisitor::default().with_error(|error| {
            print!(
                "{:?}",
                miette::Report::new(error.clone()).with_source_code(setup().content())
            );
        }),
    )
    .parse_all();
}
