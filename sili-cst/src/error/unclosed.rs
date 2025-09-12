#[macro_export]
macro_rules! unclosed_block_error {
    ($source:expr,$start:expr,$end:expr) => {{
        use ariadne::{Label, Report, ReportKind};
        Report::build(
            ReportKind::Error,
            ($source.id(), $start.span().to_ops_range()),
        )
        .with_code(2)
        .with_label(
            Label::new(($source.id(), $start.span().to_ops_range())).with_message("Start of block"),
        )
        .with_label(
            Label::new(($source.id(), $end.span().to_ops_range())).with_message("End of source"),
        )
        .with_label(
            Label::new(($source.id(), $end.span().to_ops_range()))
                .with_message(format!("Try adding a '{BRACE_CLOSE}' after this")),
        )
        .with_note("All block must be closed")
        .with_help(format!("Use '{BRACE_CLOSE}' in the end of the block"))
        .finish()
    }};
}
#[macro_export]
macro_rules! unclosed_parent_error {
    ($source:expr,$start:expr,$end:expr) => {{
        use ariadne::{Label, Report, ReportKind};
        Report::build(
            ReportKind::Error,
            ($source.id(), $start.span().to_ops_range()),
        )
        .with_code(2)
        .with_label(
            Label::new(($source.id(), $start.span().to_ops_range()))
                .with_message("Start of parent"),
        )
        .with_label(
            Label::new(($source.id(), $end.span().to_ops_range())).with_message("End of source"),
        )
        .with_label(
            Label::new(($source.id(), $end.span().to_ops_range()))
                .with_message(format!("Try adding a '{PARENT_CLOSE}' after this")),
        )
        .with_note("All block must be closed")
        .with_help(format!("Use '{PARENT_CLOSE}' in the end of the block"))
        .finish()
    }};
}
