use crate::types::Type;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NumericLiteral {
    Integer(String),
    Float(String),
}

impl NumericLiteral {
    pub fn default_type(&self) -> Type {
        match self {
            Self::Integer(_) => Type::I64,
            Self::Float(_) => Type::F64,
        }
    }

    pub fn is_integer(&self) -> bool {
        matches!(self, Self::Integer(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Self::Float(_))
    }

    pub fn raw(&self) -> &str {
        match self {
            Self::Integer(value) => value,
            Self::Float(value) => value,
        }
    }
    pub fn as_f64(&self) -> Result<f64, String> {
        let value = self
            .raw()
            .parse::<f64>()
            .map_err(|_| format!("Invalid numeric literal '{}'", self.raw()))?;

        if !value.is_finite() {
            return Err(format!(
                "Numeric literal '{}' exceeds finite f64 range",
                self.raw()
            ));
        }

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // LIT-001
    #[test]
    fn test_integer_literal() {
        let literal = NumericLiteral::Integer("42".into());

        assert_eq!(literal.raw(), "42");
    }

    // LIT-002
    #[test]
    fn test_float_literal() {
        let literal = NumericLiteral::Float("3.14".into());

        assert_eq!(literal.raw(), "3.14");
    }

    // LIT-003
    #[test]
    fn test_default_integer_type() {
        let literal = NumericLiteral::Integer("42".into());

        assert_eq!(literal.default_type(), Type::I64);
    }

    // LIT-004
    #[test]
    fn test_default_float_type() {
        let literal = NumericLiteral::Float("3.14".into());

        assert_eq!(literal.default_type(), Type::F64);
    }

    // LIT-005
    #[test]
    fn test_integer_classification() {
        let literal = NumericLiteral::Integer("42".into());

        assert!(literal.is_integer());
        assert!(!literal.is_float());
    }

    // LIT-006
    #[test]
    fn test_float_classification() {
        let literal = NumericLiteral::Float("42.0".into());

        assert!(literal.is_float());
        assert!(!literal.is_integer());
    }

    // LIT-007
    #[test]
    fn test_large_integer_preservation() {
        let literal = NumericLiteral::Integer("18446744073709551615".into());

        assert_eq!(literal.raw(), "18446744073709551615");
    }

    // LIT-008
    #[test]
    fn test_decimal_preservation() {
        let literal = NumericLiteral::Float("3.141592653589793238462643383279".into());

        assert_eq!(literal.raw(), "3.141592653589793238462643383279");
    }

    // LIT-009
    #[test]
    fn test_literal_distinction() {
        let integer = NumericLiteral::Integer("42".into());
        let float = NumericLiteral::Float("42.0".into());

        assert_ne!(integer, float);
    }

    // LIT-010
    #[test]
    fn test_zero_representation() {
        let integer = NumericLiteral::Integer("0".into());
        let float = NumericLiteral::Float("0.0".into());

        assert_eq!(integer.default_type(), Type::I64);
        assert_eq!(float.default_type(), Type::F64);

        assert_ne!(integer, float);
    }
    // LIT-011
    #[test]
    fn test_integer_to_f64() {
        let literal = NumericLiteral::Integer("42".into());

        assert_eq!(literal.as_f64().unwrap(), 42.0);
    }

    // LIT-012
    #[test]
    fn test_float_to_f64() {
        let literal = NumericLiteral::Float("3.14".into());

        assert_eq!(literal.as_f64().unwrap(), 3.14);
    }

    // LIT-013
    #[test]
    fn test_invalid_conversion() {
        let literal = NumericLiteral::Integer("invalid".into());

        assert!(literal.as_f64().is_err());
    }

    // LIT-014
    #[test]
    fn test_nonfinite_conversion() {
        let literal = NumericLiteral::Float("1e400".into());

        assert!(literal.as_f64().is_err());
    }
}
