use std::fmt::Debug;

use crate::{
    diagnostics::{Diagnostic, errors::Error},
    tree::Stmt,
    utils::ID,
};
pub struct ArenaVisitor<E: Fn(&Error)> {
    pub error: Option<E>,
}
impl<E: Fn(&Error)> Default for ArenaVisitor<E> {
    fn default() -> Self {
        Self { error: None }
    }
}
impl<E: Fn(&Error)> Debug for ArenaVisitor<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArenaVisitor")
            .field(
                "error",
                match self.error.as_ref() {
                    Some(_) => &"on_error",
                    None => &"None",
                },
            )
            .finish()
    }
}
impl<E: Fn(&Error)> ArenaVisitor<E> {
    #[must_use]
    #[inline]
    pub fn with_error(self, error: E) -> Self {
        Self { error: Some(error) }
    }
}
pub struct Arena<E: Fn(&Error)> {
    nodes: Vec<Stmt>,
    diagnostics: Vec<Diagnostic>,
    visitor: ArenaVisitor<E>,
}
impl<E: Fn(&Error)> Debug for Arena<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Arena")
            .field("nodes", &self.nodes)
            .field("diagnostics", &self.diagnostics)
            .field("visitor", &self.visitor)
            .finish()
    }
}
impl<E: Fn(&Error)> Default for Arena<E> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            diagnostics: Vec::new(),
            visitor: ArenaVisitor { error: None },
        }
    }
}
impl<E: Fn(&Error)> Arena<E> {
    #[must_use]
    #[inline]
    pub const fn new(visitor: ArenaVisitor<E>) -> Self {
        Self {
            nodes: Vec::new(),
            diagnostics: Vec::new(),
            visitor,
        }
    }
    #[inline]
    pub fn push(&mut self, stmt: Stmt) {
        self.nodes.push(stmt);
    }

    #[inline]
    pub fn push_diagnostic(&mut self, diagnostic: Diagnostic) {
        match &diagnostic {
            Diagnostic::Error(err) => {
                if let Some(handler) = self.visitor.error.as_ref() {
                    handler(err);
                }
            }
            _ => {}
        }
        self.diagnostics.push(diagnostic);
    }
    #[must_use]
    #[inline]
    pub const fn last_id(&self) -> ID {
        self.nodes.len()
    }
    //  #[must_use]
    //    pub fn push_diagnostic_with_next()
}
