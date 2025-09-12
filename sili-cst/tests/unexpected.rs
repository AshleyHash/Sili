#![feature(new_range_api)]

use std::io;

use ariadne::Source;
use sili_cst::parser::Parser;
use sili_lexer::lexer::Lexer;
use sili_source::source::Source as SourceCode;
#[test]
fn testing() -> io::Result<()> {
    let source = SourceCode::new(
        "unexpected.sili",
        r#"p * (p /p % l,juan,pedro,a*a-(b+b,pedro),(n,k k))"#,
    );
    let arena = Parser::parse(Lexer::new(&source));
    println!("{arena:#?}");
    for diag in arena.diagnostics_owned() {
        diag.eprint((source.id(), Source::from(source.content())))?;
    }
    Ok(())
}
