use crate::ast::Program;
use crate::lexer::tokenize;
use crate::literal::NumericLiteral;
use crate::parser::Parser;

// Making source to AST
pub fn parse(source: &str) -> Result<Program, String> {
    let tokens = tokenize(source)?;

    let mut parser = Parser::new(tokens);

    parser.parse_program()
}
// as usual. ChatGPT.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expr, Statement};
    use crate::literal::NumericLiteral;

    // FRT-001
    #[test]
    fn test_valid_source() {
        let program = parse("let x = 5;").unwrap();

        assert_eq!(program.statements.len(), 1);

        assert_eq!(
            program.statements[0],
            Statement::Let {
                name: "x".to_string(),
                value: Expr::Number(NumericLiteral::Integer("5".into())),
            }
        );
    }

    // FRT-002
    #[test]
    fn test_lexer_error_propagation() {
        assert!(parse("@").is_err());
    }

    // FRT-003
    #[test]
    fn test_parser_error_propagation() {
        assert!(parse("let x = ;").is_err());
    }

    // FRT-004
    #[test]
    fn test_empty_source() {
        let program = parse("").unwrap();

        assert!(program.statements.is_empty());
    }

    // FRT-005
    #[test]
    fn test_complete_source() {
        let source = r#"
            let mass = 2.0;
            let velocity = 3.0;
            let energy = 0.5 * mass * velocity * velocity;

            shout(energy);
        "#;

        let program = parse(source).unwrap();

        assert_eq!(program.statements.len(), 4);
    }

    // FRT-006
    #[test]
    fn test_float_literal() {
        let program = parse("let x = 5.0;").unwrap();

        assert_eq!(
            program.statements[0],
            Statement::Let {
                name: "x".to_string(),
                value: Expr::Number(NumericLiteral::Float("5.0".into())),
            }
        );
    }

    // FRT-007
    #[test]
    fn test_integer_float_distinction() {
        let program = parse("shout(42); shout(42.0);").unwrap();

        assert_eq!(program.statements.len(), 2);

        assert_eq!(
            program.statements[0],
            Statement::Shout(Expr::Number(NumericLiteral::Integer("42".into())))
        );

        assert_eq!(
            program.statements[1],
            Statement::Shout(Expr::Number(NumericLiteral::Float("42.0".into())))
        );
    }

    // FRT-008
    #[test]
    fn test_large_integer_preservation() {
        let program = parse("let x = 18446744073709551615;").unwrap();

        assert_eq!(
            program.statements[0],
            Statement::Let {
                name: "x".to_string(),
                value: Expr::Number(NumericLiteral::Integer("18446744073709551615".into())),
            }
        );
    }
}
