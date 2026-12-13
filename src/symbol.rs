use crate::types::Type;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub ty: Type,
    pub mutable: bool,
}
impl Symbol {
    pub fn new(name: String, ty: Type, mutable: bool) -> Self {
        Self { name, ty, mutable }
    }
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    symbols: HashMap<String, Symbol>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
        }
    }

    pub fn declare(&mut self, name: &str, ty: Type, mutable: bool) -> Result<(), String> {
        if self.symbols.contains_key(name) {
            return Err(format!("Variable '{}' is already declared", name));
        }

        if ty == Type::Void {
            return Err(format!("Variable '{}' cannot have type void", name));
        }

        let symbol = Symbol::new(name.to_string(), ty, mutable);

        self.symbols.insert(name.to_string(), symbol);

        Ok(())
    }

    pub fn lookup(&self, name: &str) -> Result<&Symbol, String> {
        self.symbols
            .get(name)
            .ok_or_else(|| format!("Undefined variable '{}'", name))
    }

    pub fn type_of(&self, name: &str) -> Result<Type, String> {
        Ok(self.lookup(name)?.ty)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.symbols.contains_key(name)
    }

    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    pub fn clear(&mut self) {
        self.symbols.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // SYM-001
    #[test]
    fn test_symbol_creation() {
        let symbol = Symbol::new("mass".into(), Type::F64, false);

        assert_eq!(symbol.name, "mass");
        assert_eq!(symbol.ty, Type::F64);
        assert!(!symbol.mutable);
    }

    // SYM-002
    #[test]
    fn test_empty_symbol_table() {
        let table = SymbolTable::new();

        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
    }

    // SYM-003
    #[test]
    fn test_variable_declaration() {
        let mut table = SymbolTable::new();

        assert!(table.declare("x", Type::I64, false).is_ok());

        assert_eq!(table.len(), 1);
    }

    // SYM-004
    #[test]
    fn test_symbol_lookup() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::F64, false).unwrap();

        let symbol = table.lookup("x").unwrap();

        assert_eq!(symbol.name, "x");
        assert_eq!(symbol.ty, Type::F64);
    }

    // SYM-005
    #[test]
    fn test_type_lookup() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I32, false).unwrap();

        assert_eq!(table.type_of("x"), Ok(Type::I32));
    }

    // SYM-006
    #[test]
    fn test_undefined_variable() {
        let table = SymbolTable::new();

        assert!(table.lookup("missing").is_err());
        assert!(table.type_of("missing").is_err());
    }

    // SYM-007
    #[test]
    fn test_duplicate_declaration() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();

        assert!(table.declare("x", Type::F64, false).is_err());

        assert_eq!(table.len(), 1);
    }

    // SYM-008
    #[test]
    fn test_immutable_symbol() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();

        assert!(!table.lookup("x").unwrap().mutable);
    }

    // SYM-009
    #[test]
    fn test_mutable_symbol() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, true).unwrap();

        assert!(table.lookup("x").unwrap().mutable);
    }

    // SYM-010
    #[test]
    fn test_multiple_declarations() {
        let mut table = SymbolTable::new();

        table.declare("mass", Type::F64, false).unwrap();
        table.declare("count", Type::I64, false).unwrap();
        table.declare("ready", Type::Bool, true).unwrap();

        assert_eq!(table.len(), 3);

        assert_eq!(table.type_of("mass"), Ok(Type::F64));
        assert_eq!(table.type_of("count"), Ok(Type::I64));
        assert_eq!(table.type_of("ready"), Ok(Type::Bool));
    }

    // SYM-011
    #[test]
    fn test_symbol_exists() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();

        assert!(table.contains("x"));
        assert!(!table.contains("y"));
    }

    // SYM-012
    #[test]
    fn test_clear_symbol_table() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();
        table.declare("y", Type::F64, false).unwrap();

        table.clear();

        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
        assert!(table.lookup("x").is_err());
    }

    // SYM-013
    #[test]
    fn test_case_sensitive_symbols() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();
        table.declare("X", Type::F64, false).unwrap();

        assert_eq!(table.len(), 2);
        assert_eq!(table.type_of("x"), Ok(Type::I64));
        assert_eq!(table.type_of("X"), Ok(Type::F64));
    }

    // SYM-014
    #[test]
    fn test_void_declaration() {
        let mut table = SymbolTable::new();

        assert!(table.declare("x", Type::Void, false).is_err());

        assert!(table.is_empty());
    }

    // SYM-015
    #[test]
    fn test_duplicate_preserves_original() {
        let mut table = SymbolTable::new();

        table.declare("x", Type::I64, false).unwrap();

        assert!(table.declare("x", Type::F64, true).is_err());

        let symbol = table.lookup("x").unwrap();

        assert_eq!(symbol.ty, Type::I64);
        assert!(!symbol.mutable);
    }
}
