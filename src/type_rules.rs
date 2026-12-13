use crate::ast::BinaryOp;
use crate::types::Type;

pub fn check_binary(left: Type, op: &BinaryOp, right: Type) -> Result<Type, String> {
    if !left.is_numeric() || !right.is_numeric() {
        return Err(format!(
            "Operator {:?} requires numeric operands, found {} and {}",
            op, left, right
        ));
    }

    if left != right {
        return Err(format!(
            "Type mismatch: cannot apply {:?} to {} and {}",
            op, left, right
        ));
    }

    match op {
        BinaryOp::Add
        | BinaryOp::Subtract
        | BinaryOp::Multiply
        | BinaryOp::Divide
        | BinaryOp::Modulo => Ok(left),
    }
}
pub fn check_negation(operand: Type) -> Result<Type, String> {
    if operand.is_signed_integer() || operand.is_float() {
        return Ok(operand);
    }

    Err(format!("Cannot negate operand of type {}", operand))
}

#[cfg(test)]
mod tests {
    use super::*;

    // TR-001
    #[test]
    fn test_integer_addition() {
        assert_eq!(
            check_binary(Type::I64, &BinaryOp::Add, Type::I64),
            Ok(Type::I64)
        );
    }

    // TR-002
    #[test]
    fn test_float_addition() {
        assert_eq!(
            check_binary(Type::F64, &BinaryOp::Add, Type::F64),
            Ok(Type::F64)
        );
    }

    // TR-003
    #[test]
    fn test_mixed_numeric_types() {
        assert!(check_binary(Type::I64, &BinaryOp::Add, Type::F64).is_err());
    }

    // TR-004
    #[test]
    fn test_integer_width_mismatch() {
        assert!(check_binary(Type::I32, &BinaryOp::Add, Type::I64).is_err());
    }

    // TR-005
    #[test]
    fn test_float_width_mismatch() {
        assert!(check_binary(Type::F32, &BinaryOp::Add, Type::F64).is_err());
    }

    // TR-006
    #[test]
    fn test_signed_unsigned_mismatch() {
        assert!(check_binary(Type::I32, &BinaryOp::Add, Type::U32).is_err());
    }

    // TR-007
    #[test]
    fn test_boolean_arithmetic() {
        assert!(check_binary(Type::Bool, &BinaryOp::Add, Type::Bool).is_err());
    }

    // TR-008
    #[test]
    fn test_void_arithmetic() {
        assert!(check_binary(Type::Void, &BinaryOp::Add, Type::Void).is_err());
    }

    // TR-009
    #[test]
    fn test_all_arithmetic_operators() {
        let operators = [
            BinaryOp::Add,
            BinaryOp::Subtract,
            BinaryOp::Multiply,
            BinaryOp::Divide,
            BinaryOp::Modulo,
        ];

        let types = [
            Type::I32,
            Type::I64,
            Type::U32,
            Type::U64,
            Type::F32,
            Type::F64,
        ];

        for ty in types {
            for op in &operators {
                assert_eq!(check_binary(ty, op, ty), Ok(ty));
            }
        }
    }

    // TR-010
    #[test]
    fn test_signed_negation() {
        assert_eq!(check_negation(Type::I32), Ok(Type::I32));

        assert_eq!(check_negation(Type::I64), Ok(Type::I64));
    }

    // TR-011
    #[test]
    fn test_float_negation() {
        assert_eq!(check_negation(Type::F32), Ok(Type::F32));

        assert_eq!(check_negation(Type::F64), Ok(Type::F64));
    }

    // TR-012
    #[test]
    fn test_unsigned_negation() {
        assert!(check_negation(Type::U32).is_err());
        assert!(check_negation(Type::U64).is_err());
    }

    // TR-013
    #[test]
    fn test_non_numeric_negation() {
        assert!(check_negation(Type::Bool).is_err());
        assert!(check_negation(Type::Void).is_err());
    }

    // TR-014
    #[test]
    fn test_type_mismatch_diagnostic() {
        let error = check_binary(Type::I64, &BinaryOp::Add, Type::F64).unwrap_err();

        assert!(error.contains("i64"));
        assert!(error.contains("f64"));
    }
}
