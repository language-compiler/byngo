use super::scope::{Scope, ScopeRef};
use super::symbol::{Symbol, SymbolKind};

#[derive(Debug)]
pub struct Resolver {
    scope: ScopeRef,
}

impl Resolver {
    pub fn new(scope: ScopeRef) -> Self {
        Self { scope }
    }

    pub fn define_variable(
      &mut self,
      name: impl Into<String>,
    ) -> Result<(), String> {

      let symbol = Symbol::new(
        name,
        SymbolKind::Variable,
      );

      self.scope
        .borrow_mut()
        .define(symbol)
    }
    pub fn enter_scope(&mut self) {
      let child = Scope::child(self.scope.clone());
      self.scope = child;
    }
    pub fn current_scope(&self) -> ScopeRef {
      self.scope.clone()
    }
    pub fn leave_scope(&mut self) {

       let parent = {
         let scope = self.scope.borrow();
         scope.parent()
       };

       if let Some(parent) = parent {
         self.scope = parent;
       }
    }

    pub fn define_function(
      &mut self,
      name: impl Into<String>,
    ) -> Result<(), String> {

      let symbol = Symbol::new(
        name,
        SymbolKind::Function,
      );

      self.scope
        .borrow_mut()
        .define(symbol)
    }

    pub fn resolve(
        &self,
        name: &str,
    ) -> Option<Symbol> {
        self.scope
            .borrow()
            .resolve(name)
    }   
    pub fn resolve_variable(
      &self,
      name: &str,
    ) -> Result<(), String> {

      if self.resolve(name).is_some() {
        Ok(())
      } else {
        Err(format!("Undefined variable '{}'", name))
      }
    }

    pub fn define_builtin(
      &mut self,
      name: impl Into<String>,
    ) -> Result<(), String> {

      let symbol = Symbol::new(
        name,
        SymbolKind::Builtin,
      );

      self.scope
        .borrow_mut()
        .define(symbol)
    }
}
