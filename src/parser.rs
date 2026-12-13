//using some of the stuff from before. lexer and ast are used
use crate::ast::{BinaryOp, Expr, Program, Statement};
use crate::lexer::{Token, TokenKind};
#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

//this is the main parser struct. the expected is 0 token currently.
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }
    //peek function - peek at the next token
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    //return the current token and advance the position
    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position)?.clone();

        self.position += 1;

        Some(token)
    }
    // assumed lexer do not append EOF
    fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }
    //the expected syntax rules
    fn expect(&mut self, expected: TokenKind) -> Result<Token, String> {
        match self.peek() {
            Some(token) if token.kind == expected => self
                .advance()
                .ok_or_else(|| "Unexpected end of input".to_string()),
            //if there is the error
            Some(token) => Err(format!(
                "RuffianError at line {}, column {}: \
                 Expected {:?}, found {:?}",
                token.line, token.column, expected, token.kind
            )),
            //if there is no token, then we have reached the end of the input
            None => Err(format!(
                "RuffianError: Expected {:?}, \
                 found end of input",
                expected
            )),
        }
    }
    //parse the primary expression
    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.advance() {
            Some(token) => match token.kind {
                TokenKind::Number(value) => Ok(Expr::Number(value)),

                TokenKind::Identifier(name) => Ok(Expr::Identifier(name)),

                TokenKind::LeftParen => {
                    let expr = self.parse_expression()?;

                    self.expect(TokenKind::RightParen)?;

                    Ok(expr)
                }

                _ => Err(format!(
                    "RuffianError at line {}, column {}: \
                         Unexpected token {:?}",
                    token.line, token.column, token.kind
                )),
            },

            None => Err("RuffianError: Unexpected end of input".to_string()),
        }
    }
    // Parse unary expressions
    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(token) if token.kind == TokenKind::Minus => {
                self.advance();

                let operand = self.parse_unary()?;

                Ok(Expr::Negate(Box::new(operand)))
            }

            _ => self.parse_primary(),
        }
    }
    // Parse multiplication and division, and modulo
    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;

        while let Some(token) = self.peek() {
            let op = match token.kind {
                TokenKind::Multiply => BinaryOp::Multiply,
                TokenKind::Divide => BinaryOp::Divide,
                TokenKind::Modulo => BinaryOp::Modulo,
                _ => break,
            };

            self.advance();

            let right = self.parse_unary()?;

            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }
    // Parse addition and subtraction
    fn parse_expression(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;

        while let Some(token) = self.peek() {
            let op = match token.kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => break,
            };

            self.advance();

            let right = self.parse_term()?;

            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }
    // Parse variable declarations
    fn parse_let(&mut self) -> Result<Statement, String> {
        self.expect(TokenKind::Let)?;

        let name = match self.advance() {
            Some(token) => match token.kind {
                TokenKind::Identifier(name) => name,

                _ => {
                    return Err(format!(
                        "RuffianError at line {}, column {}: \
                         Expected identifier, found {:?}",
                        token.line, token.column, token.kind
                    ));
                }
            },

            None => {
                return Err("RuffianError: Expected identifier, \
                     found end of input"
                    .to_string());
            }
        };

        self.expect(TokenKind::Equal)?;

        let value = self.parse_expression()?;

        self.expect(TokenKind::Semicolon)?;

        Ok(Statement::Let { name, value })
    }
    // Parse output statements
    fn parse_shout(&mut self) -> Result<Statement, String> {
        self.expect(TokenKind::Shout)?;

        self.expect(TokenKind::LeftParen)?;

        let expr = self.parse_expression()?;

        self.expect(TokenKind::RightParen)?;

        self.expect(TokenKind::Semicolon)?;

        Ok(Statement::Shout(expr))
    }
    // Identify and parse a statement
    fn parse_statement(&mut self) -> Result<Statement, String> {
        match self.peek() {
            Some(token) => match token.kind {
                TokenKind::Let => self.parse_let(),

                TokenKind::Shout => self.parse_shout(),

                _ => Err(format!(
                    "RuffianError at line {}, column {}: \
                     Expected statement, found {:?}",
                    token.line, token.column, token.kind
                )),
            },

            None => Err("RuffianError: Expected statement, \
                 found end of input"
                .to_string()),
        }
    }
    // Parse a complete Ruffian program
    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            let statement = self.parse_statement()?;

            statements.push(statement);
        }

        Ok(Program { statements })
    }
}

//as usual, im lazy. chatgpt verify the testcases.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::literal::NumericLiteral;

    fn int(value: &str) -> Expr {
        Expr::Number(NumericLiteral::Integer(value.into()))
    }

    fn float(value: &str) -> Expr {
        Expr::Number(NumericLiteral::Float(value.into()))
    }

    //remove redundancy
    fn parse_expr(source: &str) -> Expr {
        let tokens = tokenize(source).unwrap();
        let mut parser = Parser::new(tokens);

        let expr = parser.parse_expression().unwrap();

        assert!(parser.is_at_end(), "Unexpected remaining tokens");

        expr
    }

    fn binary(left: Expr, op: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    }
    fn parse_source(source: &str) -> Program {
        let tokens = tokenize(source).unwrap();

        let mut parser = Parser::new(tokens);

        let program = parser.parse_program().unwrap();

        assert!(parser.is_at_end());

        program
    }
    // having some invalid test csan make me verify stuffs
    fn assert_invalid_program(source: &str) {
        let tokens = tokenize(source).unwrap();

        let mut parser = Parser::new(tokens);

        assert!(
            parser.parse_program().is_err(),
            "Expected parser error for: {}",
            source
        );
    }

    // PAR-001
    #[test]
    fn test_parser_initialization() {
        let tokens = tokenize("let x = 2;").unwrap();
        let parser = Parser::new(tokens);

        assert_eq!(parser.position, 0);
        assert_eq!(parser.tokens.len(), 5);
    }

    // PAR-002
    #[test]
    fn test_peek() {
        let tokens = tokenize("let x = 2;").unwrap();
        let parser = Parser::new(tokens);

        assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);

        assert_eq!(parser.position, 0);
    }

    // PAR-003
    #[test]
    fn test_advance() {
        let tokens = tokenize("let x = 2;").unwrap();
        let mut parser = Parser::new(tokens);

        let token = parser.advance().unwrap();

        assert_eq!(token.kind, TokenKind::Let);
        assert_eq!(parser.position, 1);
    }

    // PAR-004
    #[test]
    fn test_empty_token_stream() {
        let parser = Parser::new(Vec::new());

        assert!(parser.is_at_end());
        assert!(parser.peek().is_none());
    }

    // PAR-005
    #[test]
    fn test_advance_at_end() {
        let mut parser = Parser::new(Vec::new());

        assert!(parser.advance().is_none());
        assert_eq!(parser.position, 0);
    }

    // PAR-006
    #[test]
    fn test_expect_valid_token() {
        let tokens = tokenize("let x = 2;").unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.expect(TokenKind::Let).is_ok());
        assert_eq!(parser.position, 1);
    }

    // PAR-007
    #[test]
    fn test_expect_invalid_token() {
        let tokens = tokenize("let x = 2;").unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.expect(TokenKind::Plus).is_err());
        assert_eq!(parser.position, 0);
    }

    // PAR-008
    #[test]
    fn test_expect_at_end() {
        let mut parser = Parser::new(Vec::new());

        assert!(parser.expect(TokenKind::Semicolon).is_err());
    }

    // PAR-009
    #[test]
    fn test_consume_all_tokens() {
        let tokens = tokenize("let x = 2;").unwrap();
        let mut parser = Parser::new(tokens);

        while !parser.is_at_end() {
            parser.advance();
        }

        assert!(parser.is_at_end());
        assert!(parser.peek().is_none());
        assert_eq!(parser.position, 5);
    }
    // PAR-010
    #[test]
    fn test_number_expression() {
        assert_eq!(parse_expr("42.0"), float("42.0"));
    }

    // PAR-011
    #[test]
    fn test_identifier_expression() {
        assert_eq!(parse_expr("mass"), Expr::Identifier("mass".to_string()));
    }

    // PAR-012
    #[test]
    fn test_parenthesized_number() {
        assert_eq!(parse_expr("(42.0)"), float("42.0"));
    }

    // PAR-013
    #[test]
    fn test_unary_negation() {
        assert_eq!(parse_expr("-5"), Expr::Negate(Box::new(int("5"))));
    }

    // PAR-014
    #[test]
    fn test_double_negation() {
        assert_eq!(
            parse_expr("--5"),
            Expr::Negate(Box::new(Expr::Negate(Box::new(int("5")))))
        );
    }
    // PAR-015
    #[test]
    fn test_addition() {
        assert_eq!(
            parse_expr("2 + 3"),
            binary(int("2"), BinaryOp::Add, int("3"))
        );
    }

    // PAR-016
    #[test]
    fn test_subtraction() {
        assert_eq!(
            parse_expr("7 - 3"),
            binary(int("7"), BinaryOp::Subtract, int("3"))
        );
    }

    // PAR-017
    #[test]
    fn test_multiplication() {
        assert_eq!(
            parse_expr("2 * 3"),
            binary(int("2"), BinaryOp::Multiply, int("3"))
        );
    }

    // PAR-018
    #[test]
    fn test_division() {
        assert_eq!(
            parse_expr("8 / 2"),
            binary(int("8"), BinaryOp::Divide, int("2"))
        );
    }
    // PAR-019
    #[test]
    fn test_operator_precedence() {
        assert_eq!(
            parse_expr("2 + 3 * 4"),
            binary(
                int("2"),
                BinaryOp::Add,
                binary(int("3"), BinaryOp::Multiply, int("4"))
            )
        );
    }

    // PAR-020
    #[test]
    fn test_parentheses_precedence() {
        assert_eq!(
            parse_expr("(2 + 3) * 4"),
            binary(
                binary(int("2"), BinaryOp::Add, int("3")),
                BinaryOp::Multiply,
                int("4")
            )
        );
    }

    // PAR-021
    #[test]
    fn test_subtraction_associativity() {
        assert_eq!(
            parse_expr("10 - 3 - 2"),
            binary(
                binary(int("10"), BinaryOp::Subtract, int("3")),
                BinaryOp::Subtract,
                int("2")
            )
        );
    }

    // PAR-022
    #[test]
    fn test_division_associativity() {
        assert_eq!(
            parse_expr("12 / 3 / 2"),
            binary(
                binary(int("12"), BinaryOp::Divide, int("3")),
                BinaryOp::Divide,
                int("2")
            )
        );
    }

    // PAR-023
    #[test]
    fn test_unary_precedence() {
        assert_eq!(
            parse_expr("-2 * 3"),
            binary(
                Expr::Negate(Box::new(int("2"))),
                BinaryOp::Multiply,
                int("3")
            )
        );
    }
    // PAR-024
    #[test]
    fn test_missing_right_parenthesis() {
        let tokens = tokenize("(2 + 3").unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.parse_expression().is_err());
    }

    // PAR-025
    #[test]
    fn test_missing_operand() {
        let tokens = tokenize("2 +").unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.parse_expression().is_err());
    }

    // PAR-026
    #[test]
    fn test_invalid_expression_start() {
        let tokens = tokenize("* 2").unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.parse_expression().is_err());
    }

    // PAR-027
    #[test]
    fn test_empty_expression() {
        let mut parser = Parser::new(Vec::new());

        assert!(parser.parse_expression().is_err());
    }
    // PAR-028
    #[test]
    fn test_let_statement() {
        let program = parse_source("let x = 5;");

        assert_eq!(
            program.statements,
            vec![Statement::Let {
                name: "x".to_string(),
                value: int("5"),
            }]
        );
    }

    // PAR-029
    #[test]
    fn test_let_expression() {
        let program = parse_source("let x = 2 + 3;");

        assert_eq!(
            program.statements,
            vec![Statement::Let {
                name: "x".to_string(),
                value: binary(int("2"), BinaryOp::Add, int("3")),
            }]
        );
    }

    // PAR-030
    #[test]
    fn test_shout_number() {
        let program = parse_source("shout(42);");

        assert_eq!(program.statements, vec![Statement::Shout(int("42"))]);
    }

    // PAR-031
    #[test]
    fn test_shout_identifier() {
        let program = parse_source("shout(x);");

        assert_eq!(
            program.statements,
            vec![Statement::Shout(Expr::Identifier("x".to_string()))]
        );
    }

    // PAR-032
    #[test]
    fn test_shout_expression() {
        let program = parse_source("shout(2 * 3);");

        assert_eq!(
            program.statements,
            vec![Statement::Shout(binary(
                int("2"),
                BinaryOp::Multiply,
                int("3")
            ))]
        );
    }
    // PAR-033
    #[test]
    fn test_missing_identifier() {
        assert_invalid_program("let = 5;");
    }

    // PAR-034
    #[test]
    fn test_missing_equal() {
        assert_invalid_program("let x 5;");
    }

    // PAR-035
    #[test]
    fn test_missing_semicolon() {
        assert_invalid_program("let x = 5");
    }

    // PAR-036
    #[test]
    fn test_missing_let_value() {
        assert_invalid_program("let x = ;");
    }

    // PAR-037
    #[test]
    fn test_shout_missing_left_parenthesis() {
        assert_invalid_program("shout 5);");
    }

    // PAR-038
    #[test]
    fn test_shout_missing_right_parenthesis() {
        assert_invalid_program("shout(5;");
    }

    // PAR-039
    #[test]
    fn test_empty_shout() {
        assert_invalid_program("shout();");
    }

    // PAR-040
    #[test]
    fn test_unknown_statement() {
        assert_invalid_program("x = 5;");
    }
    //Completed program
    // PAR-041
    #[test]
    fn test_empty_program() {
        let program = parse_source("");

        assert!(program.statements.is_empty());
    }

    // PAR-042
    #[test]
    fn test_multiple_statements() {
        let program = parse_source("let x = 2; let y = 3; shout(x + y);");

        assert_eq!(program.statements.len(), 3);

        assert_eq!(
            program.statements,
            vec![
                Statement::Let {
                    name: "x".to_string(),
                    value: int("2"),
                },
                Statement::Let {
                    name: "y".to_string(),
                    value: int("3"),
                },
                Statement::Shout(binary(
                    Expr::Identifier("x".to_string()),
                    BinaryOp::Add,
                    Expr::Identifier("y".to_string())
                )),
            ]
        );
    }

    // PAR-043
    #[test]
    fn test_multiline_program() {
        let source = r#"
            // Kinetic energy calculation

            let mass = 2.0;
            let velocity = 3.0;

            let energy = 0.5 * mass * velocity * velocity;

            shout(energy);
        "#;

        let program = parse_source(source);

        assert_eq!(program.statements.len(), 4);

        assert_eq!(
            program.statements[3],
            Statement::Shout(Expr::Identifier("energy".to_string()))
        );
    }

    // PAR-044
    #[test]
    fn test_trailing_invalid_tokens() {
        assert_invalid_program("let x = 5; shout(x); 42");
    }

    // PAR-045
    #[test]
    fn test_invalid_second_statement() {
        assert_invalid_program("let x = 5; let y = ;");
    }
    // PAR-046
    #[test]
    fn test_error_line_number() {
        let source = "let x = 2;\nlet y = ;";

        let tokens = tokenize(source).unwrap();
        let mut parser = Parser::new(tokens);

        let error = parser.parse_program().unwrap_err();

        assert!(error.contains("line 2"), "{}", error);
    }

    // PAR-047
    #[test]
    fn test_error_column_number() {
        let source = "let x = ;";

        let tokens = tokenize(source).unwrap();
        let mut parser = Parser::new(tokens);

        let error = parser.parse_program().unwrap_err();

        assert!(error.contains("column 9"), "{}", error);
    }

    // PAR-048
    #[test]
    fn test_error_unexpected_token() {
        let tokens = tokenize("let x = ;").unwrap();
        let mut parser = Parser::new(tokens);

        let error = parser.parse_program().unwrap_err();

        assert!(error.contains("Semicolon"), "{}", error);
    }

    // PAR-049
    #[test]
    fn test_error_unexpected_eof() {
        let tokens = tokenize("let x =").unwrap();
        let mut parser = Parser::new(tokens);

        let error = parser.parse_program().unwrap_err();

        assert!(error.contains("end of input"), "{}", error);
    }

    // PAR-050
    #[test]
    fn test_error_expected_semicolon() {
        let tokens = tokenize("let x = 5").unwrap();
        let mut parser = Parser::new(tokens);

        let error = parser.parse_program().unwrap_err();

        assert!(error.contains("Semicolon"), "{}", error);
    }
    // PAR-051
    #[test]
    fn test_modulo() {
        assert_eq!(
            parse_expr("10 % 3"),
            binary(int("10"), BinaryOp::Modulo, int("3"))
        );
    }
    // PAR-052
    #[test]
    fn test_integer_float_distinction() {
        assert_eq!(parse_expr("42"), int("42"));
        assert_eq!(parse_expr("42.0"), float("42.0"));
        assert_ne!(parse_expr("42"), parse_expr("42.0"));
    }

    // PAR-053
    #[test]
    fn test_large_integer_preservation() {
        assert_eq!(
            parse_expr("18446744073709551615"),
            int("18446744073709551615")
        );
    }
}
