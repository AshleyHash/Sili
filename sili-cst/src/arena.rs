use std::{fmt::Debug, ops};

use ariadne::Report;
use sili_source::span::Spanned;

use crate::{tree::Stmt, utils::ID};
#[derive(Debug)]
pub struct Arena<'arena> {
    nodes: Vec<Stmt>,
    diagnostics: Vec<Report<'arena, (&'arena str, ops::Range<usize>)>>,
}

impl<'arena> Arena<'arena> {
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    #[inline]
    pub fn push(&mut self, stmt: Stmt) {
        self.nodes.push(stmt);
    }

    #[inline]
    pub fn push_diagnostic(
        &mut self,
        diagnostic: Report<'arena, (&'arena str, ops::Range<usize>)>,
    ) {
        self.diagnostics.push(diagnostic);
    }
    #[must_use]
    #[inline]
    pub const fn last_id(&self) -> ID {
        self.nodes.len()
    }
    #[must_use]
    #[inline]
    pub fn diagnostics_ref(&self) -> &[Report<'arena, (&'arena str, ops::Range<usize>)>] {
        &self.diagnostics
    }
    #[must_use]
    #[inline]
    pub fn diagnostics_owned(self) -> Vec<Report<'arena, (&'arena str, ops::Range<usize>)>> {
        self.diagnostics
    }
    #[must_use]
    #[inline]
    pub fn nodes(&self) -> &[Stmt] {
        &self.nodes
    }
}
