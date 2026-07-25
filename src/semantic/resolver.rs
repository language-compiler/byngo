use super::scope::ScopeRef;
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
