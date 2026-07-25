use std::rc::Rc;
use std::cell::RefCell;

use super::symbol::Symbol;
use super::symbol_table::SymbolTable;

pub type ScopeRef = Rc<RefCell<Scope>>;

#[derive(Debug)]
pub struct Scope {
    symbols: SymbolTable,
    parent: Option<ScopeRef>,
}

impl Scope {
    pub fn new() -> ScopeRef {
        Rc::new(
            RefCell::new(
                Self {
                    symbols: SymbolTable::new(),
                    parent: None,
                }
            )
        )
    }
    pub fn parent(&self) -> Option<ScopeRef> {
      self.parent.clone()
    }

    pub fn child(parent: ScopeRef) -> ScopeRef {
        Rc::new(
            RefCell::new(
                Self {
                    symbols: SymbolTable::new(),
                    parent: Some(parent),
                }
            )
        )
    }

    pub fn define(
       &mut self,
       symbol: Symbol,
    ) -> Result<(), String> {

      self.symbols.insert(symbol)
    }

    pub fn resolve(
        &self,
        name: &str,
    ) -> Option<Symbol> {

        if let Some(symbol) = self.symbols.get(name) {
            return Some(symbol.clone());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow().resolve(name);
        }

        None
    }
}
