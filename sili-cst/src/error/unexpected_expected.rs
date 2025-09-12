#[macro_export]
macro_rules! unexpected_expected_error {
    ($source:expr,$span:expr,$unexpected:expr,$expected:expr) => {{
        use ariadne::{Label, Report, ReportKind};
        Report::build(
            ReportKind::Error,
            ($source.id(), $span.span().to_ops_range()),
        )
        .with_code(1)
        .with_label(
            Label::new(($source.id(), $span.span().to_ops_range())).with_message(format!(
                "Unexpected '{}',expected '{}'",
                $unexpected, $expected
            )),
        )
        .finish()
    }};
}
