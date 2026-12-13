use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Void,
}
//define types
impl Type {
    //define preset int, float, numeeric, signed vairable, matches.
    pub fn is_integer(&self) -> bool {
        matches!(self, Self::I32 | Self::I64 | Self::U32 | Self::U64)
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }

    pub fn is_numeric(&self) -> bool {
        self.is_integer() || self.is_float()
    }

    pub fn is_signed_integer(&self) -> bool {
        matches!(self, Self::I32 | Self::I64)
    }
    //matching the types
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "i32" => Some(Self::I32),
            "i64" => Some(Self::I64),
            "u32" => Some(Self::U32),
            "u64" => Some(Self::U64),
            "f32" => Some(Self::F32),
            "f64" => Some(Self::F64),
            "bool" => Some(Self::Bool),
            "void" => Some(Self::Void),
            _ => None,
        }
    }
}

//this is for display matching
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Bool => "bool",
            Self::Void => "void",
        };

        write!(f, "{}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TYPE-001
    #[test]
    fn test_type_equality() {
        assert_eq!(Type::I32, Type::I32);
        assert_eq!(Type::F64, Type::F64);
        assert_eq!(Type::Bool, Type::Bool);
    }

    // TYPE-002
    #[test]
    fn test_type_inequality() {
        assert_ne!(Type::I32, Type::I64);
        assert_ne!(Type::F32, Type::F64);
        assert_ne!(Type::I32, Type::U32);
        assert_ne!(Type::Bool, Type::Void);
    }

    // TYPE-003
    #[test]
    fn test_integer_classification() {
        assert!(Type::I32.is_integer());
        assert!(Type::I64.is_integer());
        assert!(Type::U32.is_integer());
        assert!(Type::U64.is_integer());
    }

    // TYPE-004
    #[test]
    fn test_non_integer_classification() {
        assert!(!Type::F32.is_integer());
        assert!(!Type::F64.is_integer());
        assert!(!Type::Bool.is_integer());
        assert!(!Type::Void.is_integer());
    }

    // TYPE-005
    #[test]
    fn test_float_classification() {
        assert!(Type::F32.is_float());
        assert!(Type::F64.is_float());
    }

    // TYPE-006
    #[test]
    fn test_non_float_classification() {
        assert!(!Type::I32.is_float());
        assert!(!Type::I64.is_float());
        assert!(!Type::U32.is_float());
        assert!(!Type::U64.is_float());
        assert!(!Type::Bool.is_float());
        assert!(!Type::Void.is_float());
    }

    // TYPE-007
    #[test]
    fn test_numeric_classification() {
        assert!(Type::I32.is_numeric());
        assert!(Type::I64.is_numeric());
        assert!(Type::U32.is_numeric());
        assert!(Type::U64.is_numeric());
        assert!(Type::F32.is_numeric());
        assert!(Type::F64.is_numeric());
    }

    // TYPE-008
    #[test]
    fn test_non_numeric_classification() {
        assert!(!Type::Bool.is_numeric());
        assert!(!Type::Void.is_numeric());
    }

    // TYPE-009
    #[test]
    fn test_signed_integer_classification() {
        assert!(Type::I32.is_signed_integer());
        assert!(Type::I64.is_signed_integer());
    }

    // TYPE-010
    #[test]
    fn test_unsigned_integer_classification() {
        assert!(!Type::U32.is_signed_integer());
        assert!(!Type::U64.is_signed_integer());
    }

    // TYPE-011
    #[test]
    fn test_non_integer_signed_classification() {
        assert!(!Type::F32.is_signed_integer());
        assert!(!Type::F64.is_signed_integer());
        assert!(!Type::Bool.is_signed_integer());
        assert!(!Type::Void.is_signed_integer());
    }

    // TYPE-012
    #[test]
    fn test_type_copy() {
        let original = Type::F64;
        let copied = original;

        assert_eq!(original, copied);
    }

    // TYPE-013
    #[test]
    fn test_type_hash() {
        use std::collections::HashSet;

        let mut types = HashSet::new();

        assert!(types.insert(Type::I32));
        assert!(types.insert(Type::F64));
        assert!(!types.insert(Type::I32));

        assert_eq!(types.len(), 2);
        assert!(types.contains(&Type::F64));
    }

    // TYPE-014
    #[test]
    fn test_integer_display() {
        assert_eq!(Type::I32.to_string(), "i32");
        assert_eq!(Type::I64.to_string(), "i64");
        assert_eq!(Type::U32.to_string(), "u32");
        assert_eq!(Type::U64.to_string(), "u64");
    }

    // TYPE-015
    #[test]
    fn test_float_display() {
        assert_eq!(Type::F32.to_string(), "f32");
        assert_eq!(Type::F64.to_string(), "f64");
    }

    // TYPE-016
    #[test]
    fn test_non_numeric_display() {
        assert_eq!(Type::Bool.to_string(), "bool");
        assert_eq!(Type::Void.to_string(), "void");
    }

    // TYPE-017
    #[test]
    fn test_valid_type_names() {
        assert_eq!(Type::from_name("i32"), Some(Type::I32));
        assert_eq!(Type::from_name("i64"), Some(Type::I64));
        assert_eq!(Type::from_name("u32"), Some(Type::U32));
        assert_eq!(Type::from_name("u64"), Some(Type::U64));
        assert_eq!(Type::from_name("f32"), Some(Type::F32));
        assert_eq!(Type::from_name("f64"), Some(Type::F64));
        assert_eq!(Type::from_name("bool"), Some(Type::Bool));
        assert_eq!(Type::from_name("void"), Some(Type::Void));
    }

    // TYPE-018
    #[test]
    fn test_invalid_type_names() {
        assert_eq!(Type::from_name("unknown"), None);
        assert_eq!(Type::from_name("int"), None);
        assert_eq!(Type::from_name(""), None);
        assert_eq!(Type::from_name("f128"), None);
    }

    // TYPE-019
    #[test]
    fn test_type_case_sensitivity() {
        assert_eq!(Type::from_name("F64"), None);
        assert_eq!(Type::from_name("I32"), None);
        assert_eq!(Type::from_name("Bool"), None);
    }

    // TYPE-020
    #[test]
    fn test_type_round_trip() {
        let types = [
            Type::I32,
            Type::I64,
            Type::U32,
            Type::U64,
            Type::F32,
            Type::F64,
            Type::Bool,
            Type::Void,
        ];

        for ty in types {
            let name = ty.to_string();

            assert_eq!(Type::from_name(&name), Some(ty));
        }
    }
}
