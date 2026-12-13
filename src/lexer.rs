use crate::literal::NumericLiteral;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Let,
    Identifier(String),
    Number(NumericLiteral),
    Equal,
    Plus,
    LeftParen,
    RightParen,
    Semicolon,
    Shout,
    Minus,
    Multiply,
    Divide,
    Modulo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    let mut line = 1;
    let mut column = 1;

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();

            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }

            continue;
        }

        let start_column = column;

        let kind = match ch {
            '=' | '+' | '-' | '*' | '/' | '%' | '(' | ')' | ';' => {
                chars.next();
                column += 1;

                match ch {
                    '=' => TokenKind::Equal,
                    '+' => TokenKind::Plus,
                    '-' => TokenKind::Minus,
                    '*' => TokenKind::Multiply,
                    '/' => {
                        if chars.peek() == Some(&'/') {
                            // Skip the rest of the line as a comment
                            while let Some(&c) = chars.peek() {
                                if c == '\n' {
                                    break;
                                }
                                chars.next();
                                column += 1;
                            }
                            continue; // Skip adding a token for the comment
                        } else {
                            TokenKind::Divide
                        }
                    }
                    '(' => TokenKind::LeftParen,
                    ')' => TokenKind::RightParen,
                    ';' => TokenKind::Semicolon,
                    '%' => TokenKind::Modulo,
                    _ => unreachable!(),
                }
            }

            '0'..='9' => {
                let mut number = String::new();
                let mut has_dot = false;

                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        number.push(c);
                    } else if c == '.' {
                        if has_dot {
                            return Err(format!("Invalid number at {}:{}", line, start_column));
                        }

                        has_dot = true;
                        number.push(c);
                    } else {
                        break;
                    }

                    chars.next();
                    column += 1;
                }

                let literal = if has_dot {
                    NumericLiteral::Float(number)
                } else {
                    NumericLiteral::Integer(number)
                };

                TokenKind::Number(literal)
            }

            'a'..='z' | 'A'..='Z' | '_' => {
                let mut word = String::new();

                while let Some(&c) = chars.peek() {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        word.push(c);
                        chars.next();
                        column += 1;
                    } else {
                        break;
                    }
                }

                match word.as_str() {
                    "let" => TokenKind::Let,
                    "shout" => TokenKind::Shout,
                    _ => TokenKind::Identifier(word),
                }
            }

            _ => {
                return Err(format!(
                    "Unexpected character '{}' at {}:{}",
                    ch, line, column
                ));
            }
        };

        tokens.push(Token {
            kind,
            line,
            column: start_column,
        });
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::literal::NumericLiteral;
    fn int(value: &str) -> TokenKind {
        TokenKind::Number(NumericLiteral::Integer(value.into()))
    }

    fn float(value: &str) -> TokenKind {
        TokenKind::Number(NumericLiteral::Float(value.into()))
    }
    #[test]
    fn full_program_test() {
        let source = r#"
            let x = 2.0;
            let y = 3.0;
            shout(x + y);
            shout(x - y);
        "#;

        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens.len(), 24);
    }
    #[test]
    fn test_arithmetic() {
        let tokens = tokenize("10 + 5;").unwrap();

        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].kind, int("10"));
        assert_eq!(tokens[1].kind, TokenKind::Plus);
        assert_eq!(tokens[2].kind, int("5"));
        assert_eq!(tokens[3].kind, TokenKind::Semicolon);
    }

    #[test]
    fn test_keywords() {
        let tokens = tokenize("let x = 42;").unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("x".to_string()));
    }

    #[test]
    fn test_line_tracking() {
        let tokens = tokenize("let x = 1;\nshout(x);").unwrap();

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[5].line, 2);
        assert_eq!(tokens[5].column, 1);
    }

    #[test]
    fn test_invalid_character() {
        assert!(tokenize("let x = @;").is_err());
    }

    #[test]
    fn test_decimal_number() {
        let tokens = tokenize("3.14").unwrap();

        assert_eq!(tokens[0].kind, float("3.14"));
    }
    #[test]
    fn test_shout_keyword() {
        let tokens = tokenize("shout(x);").unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Shout);
    }
    // LEX-001
    #[test]
    fn test_arithmetic_operators() {
        let tokens = tokenize("+ - * /").unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Plus,
                TokenKind::Minus,
                TokenKind::Multiply,
                TokenKind::Divide,
            ]
        );
    }

    // LEX-002
    #[test]
    fn test_keyword_recognition() {
        let tokens = tokenize("let shout").unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Shout);
    }

    // LEX-003
    #[test]
    fn test_keyword_like_identifiers() {
        let tokens = tokenize("letter shouting letx").unwrap();
        assert_eq!(tokens.len(), 3);

        assert_eq!(tokens[0].kind, TokenKind::Identifier("letter".to_string()));
        assert_eq!(
            tokens[1].kind,
            TokenKind::Identifier("shouting".to_string())
        );
        assert_eq!(tokens[2].kind, TokenKind::Identifier("letx".to_string()));
    }

    // LEX-004
    #[test]
    fn test_identifier_with_underscore() {
        let tokens = tokenize("_x my_variable x2").unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].kind, TokenKind::Identifier("_x".to_string()));
        assert_eq!(
            tokens[1].kind,
            TokenKind::Identifier("my_variable".to_string())
        );
        assert_eq!(tokens[2].kind, TokenKind::Identifier("x2".to_string()));
    }
    // LEX-005
    #[test]
    fn test_adjacent_tokens() {
        let tokens = tokenize("shout(2+3*4);").unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Shout,
                TokenKind::LeftParen,
                int("2"),
                TokenKind::Plus,
                int("3"),
                TokenKind::Multiply,
                int("4"),
                TokenKind::RightParen,
                TokenKind::Semicolon,
            ]
        );
    }
    // LEX-006
    #[test]
    fn test_integer_literal() {
        let tokens = tokenize("42").unwrap();

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, int("42"));
    }

    // LEX-007
    #[test]
    fn test_decimal_literal() {
        let tokens = tokenize("3.14159").unwrap();

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, float("3.14159"));
    }

    // LEX-008
    #[test]
    fn test_zero_literal() {
        let tokens = tokenize("0 0.0").unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, int("0"));
        assert_eq!(tokens[1].kind, float("0.0"));
    }

    // LEX-009
    #[test]
    fn test_negative_number_tokenization() {
        let tokens = tokenize("-42").unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Minus);
        assert_eq!(tokens[1].kind, int("42"));
    }

    // LEX-010
    #[test]
    fn test_malformed_decimal() {
        let result = tokenize("3.14.15");

        assert!(result.is_err());
    }
    // LEX-011
    #[test]
    fn test_empty_source() {
        let tokens = tokenize("").unwrap();

        assert!(tokens.is_empty());
    }

    // LEX-012
    #[test]
    fn test_whitespace_only() {
        let tokens = tokenize(" \t\n\r\n  ").unwrap();

        assert!(tokens.is_empty());
    }

    // LEX-013
    #[test]
    fn test_single_line_comment() {
        let tokens = tokenize("// This is a comment\n").unwrap();

        assert!(tokens.is_empty());
    }

    // LEX-014
    #[test]
    fn test_inline_comment() {
        let tokens = tokenize("let x = 2; // Comment").unwrap();

        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Equal,
                int("2"),
                TokenKind::Semicolon,
            ]
        );
    }

    // LEX-015
    #[test]
    fn test_comment_at_eof() {
        let tokens = tokenize("// Comment without newline").unwrap();

        assert!(tokens.is_empty());
    }
    // LEX-016
    #[test]
    fn test_first_token_position() {
        let tokens = tokenize("let").unwrap();

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].column, 1);
    }

    // LEX-017
    #[test]
    fn test_multiline_positions() {
        let tokens = tokenize("let\nshout").unwrap();

        assert_eq!(tokens.len(), 2);

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].column, 1);

        assert_eq!(tokens[1].line, 2);
        assert_eq!(tokens[1].column, 1);
    }

    // LEX-018
    #[test]
    fn test_leading_whitespace_position() {
        let tokens = tokenize("   let").unwrap();

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].column, 4);
    }

    // LEX-019
    #[test]
    fn test_position_after_comment() {
        let tokens = tokenize("// comment\nlet").unwrap();

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].line, 2);
        assert_eq!(tokens[0].column, 1);
    }

    // LEX-020
    #[test]
    fn test_multicharacter_token_positions() {
        let tokens = tokenize("let variable = 3.14;").unwrap();

        assert_eq!(tokens.len(), 5);

        assert_eq!(tokens[0].column, 1);
        assert_eq!(tokens[1].column, 5);
        assert_eq!(tokens[2].column, 14);
        assert_eq!(tokens[3].column, 16);
        assert_eq!(tokens[4].column, 20);

        assert!(tokens.iter().all(|token| token.line == 1));
    }
    // LEX-021
    #[test]
    fn test_illegal_character() {
        let result = tokenize("@");

        assert!(result.is_err());
    }

    // LEX-022
    #[test]
    fn test_illegal_character_in_program() {
        let result = tokenize("let x = @;");

        assert!(result.is_err());
    }

    // LEX-023
    #[test]
    fn test_illegal_character_position() {
        let error = tokenize("let x = 2;\n  @").unwrap_err();

        assert!(error.contains('@'));

        assert!(
            error.contains("2:3"),
            "Expected error at line 2, column 3; got: {}",
            error
        );
    }
    // LEX-024
    #[test]
    fn test_complete_declaration() {
        let tokens = tokenize("let x = 2;").unwrap();

        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Equal,
                int("2"),
                TokenKind::Semicolon,
            ]
        );
    }

    // LEX-025
    #[test]
    fn test_complete_arithmetic_expression() {
        let tokens = tokenize("shout(8 / 2 - 1);").unwrap();

        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Shout,
                TokenKind::LeftParen,
                int("8"),
                TokenKind::Divide,
                int("2"),
                TokenKind::Minus,
                int("1"),
                TokenKind::RightParen,
                TokenKind::Semicolon,
            ]
        );
    }

    // LEX-026
    #[test]
    fn test_multiple_statements() {
        let source = "
            let x = 2;
            let y = 3;
            shout(x + y);
        ";

        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Equal,
                int("2"),
                TokenKind::Semicolon,
                TokenKind::Let,
                TokenKind::Identifier("y".to_string()),
                TokenKind::Equal,
                int("3"),
                TokenKind::Semicolon,
                TokenKind::Shout,
                TokenKind::LeftParen,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Plus,
                TokenKind::Identifier("y".to_string()),
                TokenKind::RightParen,
                TokenKind::Semicolon,
            ]
        );
    }

    // LEX-027
    #[test]
    fn test_multiline_complete_program() {
        let source = concat!(
            "// Ruffian lexer experiment\n",
            "let x = 2.0;\n",
            "let y = 3.0;\n",
            "shout(x + y); // Addition\n",
            "shout(x - y);"
        );
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Equal,
                float("2.0"),
                TokenKind::Semicolon,
                TokenKind::Let,
                TokenKind::Identifier("y".to_string()),
                TokenKind::Equal,
                float("3.0"),
                TokenKind::Semicolon,
                TokenKind::Shout,
                TokenKind::LeftParen,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Plus,
                TokenKind::Identifier("y".to_string()),
                TokenKind::RightParen,
                TokenKind::Semicolon,
                TokenKind::Shout,
                TokenKind::LeftParen,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Minus,
                TokenKind::Identifier("y".to_string()),
                TokenKind::RightParen,
                TokenKind::Semicolon,
            ]
        );
        for i in [0, 5, 10, 17] {
            println!(
                "Token {}: {:?}, line {}, column {}",
                i, tokens[i].kind, tokens[i].line, tokens[i].column
            );
        }
        assert_eq!(tokens[0].line, 2);
        assert_eq!(tokens[5].line, 3);
        assert_eq!(tokens[10].line, 4);
        assert_eq!(tokens[17].line, 5);

        assert_eq!(tokens[0].column, 1);
        assert_eq!(tokens[5].column, 1);
        assert_eq!(tokens[10].column, 1);
        assert_eq!(tokens[17].column, 1);
    }

    // LEX-028
    #[test]
    fn test_integer_float_distinction() {
        let tokens = tokenize("42 42.0").unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, int("42"));
        assert_eq!(tokens[1].kind, float("42.0"));
    }

    // LEX-029
    #[test]
    fn test_large_integer_preservation() {
        let tokens = tokenize("18446744073709551615").unwrap();

        assert_eq!(tokens[0].kind, int("18446744073709551615"));
    }

    // LEX-030
    #[test]
    fn test_decimal_precision_preservation() {
        let tokens = tokenize("3.141592653589793238462643").unwrap();

        assert_eq!(tokens[0].kind, float("3.141592653589793238462643"));
    }

    // LEX-031
    #[test]
    fn test_multiple_decimal_points() {
        assert!(tokenize("3.14.15").is_err());
    }

    // LEX-032
    #[test]
    fn test_negative_integer_literal() {
        let tokens = tokenize("-42").unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Minus);
        assert_eq!(tokens[1].kind, int("42"));
    }
}
