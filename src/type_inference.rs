use crate::ast::Expr;
use crate::symbol::SymbolTable;
use crate::type_rules::{check_binary, check_negation};
use crate::types::Type;

pub fn infer_expr(expr: &Expr, symbols: &SymbolTable) -> Result<Type, String> {
    match expr {
        Expr::Number(literal) => Ok(literal.default_type()),

        Expr::Identifier(name) => symbols.type_of(name),

        Expr::Negate(inner) => {
            let operand_type = infer_expr(inner, symbols)?;

            check_negation(operand_type)
        }

        Expr::Binary { left, op, right } => {
            let left_type = infer_expr(left, symbols)?;

            let right_type = infer_expr(right, symbols)?;

            check_binary(left_type, op, right_type)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::BinaryOp;
    use crate::literal::NumericLiteral;

    fn int(value: &str) -> Expr {
        Expr::Number(NumericLiteral::Integer(value.into()))
    }

    fn float(value: &str) -> Expr {
        Expr::Number(NumericLiteral::Float(value.into()))
    }

    fn identifier(name: &str) -> Expr {
        Expr::Identifier(name.into())
    }

    fn binary(left: Expr, op: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    }

    // INF-001
    #[test]
    fn test_integer_inference() {
        let symbols = SymbolTable::new();

        assert_eq!(infer_expr(&int("42"), &symbols), Ok(Type::I64));
    }

    // INF-002
    #[test]
    fn test_float_inference() {
        let symbols = SymbolTable::new();

        assert_eq!(infer_expr(&float("3.14"), &symbols), Ok(Type::F64));
    }

    // INF-003
    #[test]
    fn test_identifier_inference() {
        let mut symbols = SymbolTable::new();

        symbols.declare("mass", Type::F64, false).unwrap();

        assert_eq!(infer_expr(&identifier("mass"), &symbols), Ok(Type::F64));
    }

    // INF-004
    #[test]
    fn test_undefined_identifier() {
        let symbols = SymbolTable::new();

        assert!(infer_expr(&identifier("x"), &symbols).is_err());
    }

    // INF-005
    #[test]
    fn test_integer_addition() {
        let symbols = SymbolTable::new();

        let expr = binary(int("2"), BinaryOp::Add, int("3"));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::I64));
    }

    // INF-006
    #[test]
    fn test_float_multiplication() {
        let symbols = SymbolTable::new();

        let expr = binary(float("2.0"), BinaryOp::Multiply, float("3.0"));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::F64));
    }

    // INF-007
    #[test]
    fn test_mixed_type_rejection() {
        let symbols = SymbolTable::new();

        let expr = binary(int("2"), BinaryOp::Add, float("3.0"));

        assert!(infer_expr(&expr, &symbols).is_err());
    }

    // INF-008
    #[test]
    fn test_integer_negation() {
        let symbols = SymbolTable::new();

        let expr = Expr::Negate(Box::new(int("42")));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::I64));
    }

    // INF-009
    #[test]
    fn test_float_negation() {
        let symbols = SymbolTable::new();

        let expr = Expr::Negate(Box::new(float("3.14")));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::F64));
    }

    // INF-010
    #[test]
    fn test_unsigned_negation() {
        let mut symbols = SymbolTable::new();

        symbols.declare("x", Type::U64, false).unwrap();

        let expr = Expr::Negate(Box::new(identifier("x")));

        assert!(infer_expr(&expr, &symbols).is_err());
    }

    // INF-011
    #[test]
    fn test_nested_expression() {
        let symbols = SymbolTable::new();

        let expr = binary(
            int("2"),
            BinaryOp::Add,
            binary(int("3"), BinaryOp::Multiply, int("4")),
        );

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::I64));
    }

    // INF-012
    #[test]
    fn test_nested_type_mismatch() {
        let symbols = SymbolTable::new();

        let expr = binary(
            int("2"),
            BinaryOp::Add,
            binary(int("3"), BinaryOp::Multiply, float("4.0")),
        );

        assert!(infer_expr(&expr, &symbols).is_err());
    }

    // INF-013
    #[test]
    fn test_variable_arithmetic() {
        let mut symbols = SymbolTable::new();

        symbols.declare("x", Type::F64, false).unwrap();

        symbols.declare("y", Type::F64, false).unwrap();

        let expr = binary(identifier("x"), BinaryOp::Multiply, identifier("y"));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::F64));
    }

    // INF-014
    #[test]
    fn test_variable_type_mismatch() {
        let mut symbols = SymbolTable::new();

        symbols.declare("x", Type::I64, false).unwrap();

        symbols.declare("y", Type::F64, false).unwrap();

        let expr = binary(identifier("x"), BinaryOp::Add, identifier("y"));

        assert!(infer_expr(&expr, &symbols).is_err());
    }

    // INF-015
    #[test]
    fn test_modulo_inference() {
        let symbols = SymbolTable::new();

        let expr = binary(int("390"), BinaryOp::Modulo, int("360"));

        assert_eq!(infer_expr(&expr, &symbols), Ok(Type::I64));
    }

    // INF-016
    #[test]
    fn test_boolean_arithmetic_rejection() {
        let mut symbols = SymbolTable::new();

        symbols.declare("ready", Type::Bool, false).unwrap();

        let expr = binary(identifier("ready"), BinaryOp::Add, identifier("ready"));

        assert!(infer_expr(&expr, &symbols).is_err());
    }
}
