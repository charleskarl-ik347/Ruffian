#[derive(Debug, Clone, PartialEq)]
//set operations enum
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

#[derive(Debug, Clone, PartialEq)]
//set expression enum
pub enum Expr {
    Number(f64),
    Identifier(String),

    Negate(Box<Expr>),

    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
//set statement enums
pub enum Statement {
    Let { name: String, value: Expr },
    Shout(Expr),
}

#[derive(Debug, Clone, PartialEq)]
// run the program enum
pub struct Program {
    pub statements: Vec<Statement>,
}

//testcases. since im lazy so the testcases are contributed by ai assitted coding

#[cfg(test)]
mod tests {
    use super::*;

    // ==========================================
    // BASIC EXPRESSIONS
    // ==========================================

    // AST-001
    #[test]
    fn test_number_expression() {
        let expr = Expr::Number(42.0);

        assert_eq!(expr, Expr::Number(42.0));
    }

    // AST-002
    #[test]
    fn test_identifier_expression() {
        let expr = Expr::Identifier("x".to_string());

        assert_eq!(expr, Expr::Identifier("x".to_string()));
    }

    // ==========================================
    // ARITHMETIC EXPRESSIONS
    // ==========================================

    // AST-003
    #[test]
    fn test_addition_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Number(3.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, Expr::Number(2.0));
                assert_eq!(op, BinaryOp::Add);
                assert_eq!(*right, Expr::Number(3.0));
            }
            _ => panic!("Expected addition expression"),
        }
    }

    // AST-004
    #[test]
    fn test_subtraction_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(8.0)),
            op: BinaryOp::Subtract,
            right: Box::new(Expr::Number(3.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, Expr::Number(8.0));
                assert_eq!(op, BinaryOp::Subtract);
                assert_eq!(*right, Expr::Number(3.0));
            }
            _ => panic!("Expected subtraction expression"),
        }
    }

    // AST-005
    #[test]
    fn test_multiplication_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(4.0)),
            op: BinaryOp::Multiply,
            right: Box::new(Expr::Number(5.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, Expr::Number(4.0));
                assert_eq!(op, BinaryOp::Multiply);
                assert_eq!(*right, Expr::Number(5.0));
            }
            _ => panic!("Expected multiplication expression"),
        }
    }

    // AST-006
    #[test]
    fn test_division_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(10.0)),
            op: BinaryOp::Divide,
            right: Box::new(Expr::Number(2.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, Expr::Number(10.0));
                assert_eq!(op, BinaryOp::Divide);
                assert_eq!(*right, Expr::Number(2.0));
            }
            _ => panic!("Expected division expression"),
        }
    }

    // AST-007
    #[test]
    fn test_unary_negation() {
        let expr = Expr::Negate(Box::new(Expr::Number(5.0)));

        match expr {
            Expr::Negate(inner) => {
                assert_eq!(*inner, Expr::Number(5.0));
            }
            _ => panic!("Expected negation expression"),
        }
    }

    // AST-008
    #[test]
    fn test_double_negation() {
        let expr = Expr::Negate(Box::new(Expr::Negate(Box::new(Expr::Number(5.0)))));

        match expr {
            Expr::Negate(outer) => match *outer {
                Expr::Negate(inner) => {
                    assert_eq!(*inner, Expr::Number(5.0));
                }
                _ => panic!("Expected inner negation"),
            },
            _ => panic!("Expected outer negation"),
        }
    }

    // ==========================================
    // RECURSIVE EXPRESSIONS
    // ==========================================

    // AST-009
    // Represents: (2 + 3) + 4
    #[test]
    fn test_nested_binary_expression() {
        let inner = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Number(3.0)),
        };

        let expr = Expr::Binary {
            left: Box::new(inner.clone()),
            op: BinaryOp::Add,
            right: Box::new(Expr::Number(4.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, inner);
                assert_eq!(op, BinaryOp::Add);
                assert_eq!(*right, Expr::Number(4.0));
            }
            _ => panic!("Expected nested binary expression"),
        }
    }

    // AST-010
    // Represents: 2 + 3 * 4
    #[test]
    fn test_operator_precedence_structure() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Binary {
                left: Box::new(Expr::Number(3.0)),
                op: BinaryOp::Multiply,
                right: Box::new(Expr::Number(4.0)),
            }),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(*left, Expr::Number(2.0));
                assert_eq!(op, BinaryOp::Add);

                assert_eq!(
                    *right,
                    Expr::Binary {
                        left: Box::new(Expr::Number(3.0)),
                        op: BinaryOp::Multiply,
                        right: Box::new(Expr::Number(4.0)),
                    }
                );
            }
            _ => panic!("Expected precedence structure"),
        }
    }

    // AST-011
    // Represents: (2 + 3) * 4
    #[test]
    fn test_parenthesized_expression_structure() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Binary {
                left: Box::new(Expr::Number(2.0)),
                op: BinaryOp::Add,
                right: Box::new(Expr::Number(3.0)),
            }),
            op: BinaryOp::Multiply,
            right: Box::new(Expr::Number(4.0)),
        };

        match expr {
            Expr::Binary { left, op, right } => {
                assert_eq!(op, BinaryOp::Multiply);
                assert_eq!(*right, Expr::Number(4.0));

                assert_eq!(
                    *left,
                    Expr::Binary {
                        left: Box::new(Expr::Number(2.0)),
                        op: BinaryOp::Add,
                        right: Box::new(Expr::Number(3.0)),
                    }
                );
            }
            _ => panic!("Expected parenthesized structure"),
        }
    }

    // AST-012
    // Represents: -(2 + 3)
    #[test]
    fn test_negated_binary_expression() {
        let inner = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Number(3.0)),
        };

        let expr = Expr::Negate(Box::new(inner.clone()));

        match expr {
            Expr::Negate(value) => {
                assert_eq!(*value, inner);
            }
            _ => panic!("Expected negated binary expression"),
        }
    }

    // ==========================================
    // STATEMENTS
    // ==========================================

    // AST-013
    // Represents: let x = 42;
    #[test]
    fn test_variable_declaration() {
        let statement = Statement::Let {
            name: "x".to_string(),
            value: Expr::Number(42.0),
        };

        match statement {
            Statement::Let { name, value } => {
                assert_eq!(name, "x");
                assert_eq!(value, Expr::Number(42.0));
            }
            _ => panic!("Expected let statement"),
        }
    }

    // AST-014
    // Represents: shout(42);
    #[test]
    fn test_shout_number() {
        let statement = Statement::Shout(Expr::Number(42.0));

        match statement {
            Statement::Shout(expr) => {
                assert_eq!(expr, Expr::Number(42.0));
            }
            _ => panic!("Expected shout statement"),
        }
    }

    // AST-015
    // Represents: shout(x);
    #[test]
    fn test_shout_identifier() {
        let statement = Statement::Shout(Expr::Identifier("x".to_string()));

        match statement {
            Statement::Shout(expr) => {
                assert_eq!(expr, Expr::Identifier("x".to_string()));
            }
            _ => panic!("Expected shout identifier"),
        }
    }

    // AST-016
    // Represents: shout(2 + 3);
    #[test]
    fn test_shout_binary_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Number(3.0)),
        };

        let statement = Statement::Shout(expr.clone());

        match statement {
            Statement::Shout(value) => {
                assert_eq!(value, expr);
            }
            _ => panic!("Expected shout binary expression"),
        }
    }

    // AST-017
    // Represents: let x = 2 + 3 * 4;
    #[test]
    fn test_declaration_with_nested_expression() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(2.0)),
            op: BinaryOp::Add,
            right: Box::new(Expr::Binary {
                left: Box::new(Expr::Number(3.0)),
                op: BinaryOp::Multiply,
                right: Box::new(Expr::Number(4.0)),
            }),
        };

        let statement = Statement::Let {
            name: "x".to_string(),
            value: expr.clone(),
        };

        match statement {
            Statement::Let { name, value } => {
                assert_eq!(name, "x");
                assert_eq!(value, expr);
            }
            _ => panic!("Expected nested let statement"),
        }
    }

    // ==========================================
    // PROGRAM STRUCTURE
    // ==========================================

    // AST-018
    #[test]
    fn test_empty_program() {
        let program = Program { statements: vec![] };

        assert!(program.statements.is_empty());
        assert_eq!(program.statements.len(), 0);
    }

    // AST-019
    // Represents: let x = 42;
    #[test]
    fn test_single_statement_program() {
        let statement = Statement::Let {
            name: "x".to_string(),
            value: Expr::Number(42.0),
        };

        let program = Program {
            statements: vec![statement.clone()],
        };

        assert_eq!(program.statements.len(), 1);
        assert_eq!(program.statements[0], statement);
    }

    // AST-020
    // Represents:
    // let x = 10;
    // let y = 20;
    // shout(x + y);
    #[test]
    fn test_multiple_statement_program() {
        let first = Statement::Let {
            name: "x".to_string(),
            value: Expr::Number(10.0),
        };

        let second = Statement::Let {
            name: "y".to_string(),
            value: Expr::Number(20.0),
        };

        let third = Statement::Shout(Expr::Binary {
            left: Box::new(Expr::Identifier("x".to_string())),
            op: BinaryOp::Add,
            right: Box::new(Expr::Identifier("y".to_string())),
        });

        let program = Program {
            statements: vec![first.clone(), second.clone(), third.clone()],
        };

        assert_eq!(program.statements.len(), 3);
        assert_eq!(program.statements[0], first);
        assert_eq!(program.statements[1], second);
        assert_eq!(program.statements[2], third);
    }
}
