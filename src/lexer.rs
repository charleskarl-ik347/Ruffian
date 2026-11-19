#[derive(Debug, Clone, PartialEq)]
//set up the token enum for the lexer
pub enum TokenKind {
    Let,
    Identifier(String),
    Number(f64),
    Equal,
    Plus,
    LeftParen,
    RightParen,
    Semicolon,
    Shout,
    Minus,
    Multiply,
    Divide,
}

pub fn tokenize(source: &str) -> Result<Vec<TokenKind>, String> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(&ch) = chars.peek() {
        match ch {
            c if c.is_whitespace() => {
                chars.next();
            }
            '=' => {
                tokens.push(TokenKind::Equal);
                chars.next();
            }

            '+' => {
                tokens.push(TokenKind::Plus);
                chars.next();
            }

            '-' => {
                tokens.push(TokenKind::Minus);
                chars.next();
            }

            '*' => {
                tokens.push(TokenKind::Multiply);
                chars.next();
            }

            '/' => {
                tokens.push(TokenKind::Divide);
                chars.next();
            }

            '(' => {
                tokens.push(TokenKind::LeftParen);
                chars.next();
            }

            ')' => {
                tokens.push(TokenKind::RightParen);
                chars.next();
            }

            ';' => {
                tokens.push(TokenKind::Semicolon);
                chars.next();
            }

            // Read a numeric literal.
            c if c.is_ascii_digit() => {
                let mut number = String::new();

                while let Some(&next) = chars.peek() {
                    if next.is_ascii_digit() || next == '.' {
                        number.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                let value = number
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid number: {number}"))?;

                tokens.push(TokenKind::Number(value));
            }
            //if it is a alphabetic character, read the identifier
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut identifier = String::new();

                while let Some(&next) = chars.peek() {
                    if next.is_ascii_alphanumeric() || next == '_' {
                        identifier.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                let token = match identifier.as_str() {
                    "let" => TokenKind::Let,
                    "shout" => TokenKind::Shout,
                    _ => TokenKind::Identifier(identifier),
                };
                tokens.push(token);
            }
            //read the comment and ignore it
            '/' => {
                chars.next();

                if chars.peek() == Some(&'/') {
                    for next in chars.by_ref() {
                        if next == '\n' {
                            break;
                        }
                    }
                } else {
                    return Err("Unexpected character: /".to_string());
                }
            }
            //Reject unsupported chars
            _ => {
                return Err(format!("Unexpected character: {ch}"));
            }
        }
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_token_kind() {
        let token = TokenKind::Number(2.0);
        assert_eq!(token, TokenKind::Number(2.0));
    }
    #[test]
    fn test_tokenize_declaration() {
        let tokens = tokenize("let x = 2.0;").unwrap();

        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("x".to_string()),
                TokenKind::Equal,
                TokenKind::Number(2.0),
                TokenKind::Semicolon,
            ]
        );
    }

    #[test]
    fn test_tokenize_shout() {
        let tokens = tokenize("shout(x+y);").unwrap();

        assert_eq!(
            tokens,
            vec![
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

    #[test]
    fn test_invalid_character() {
        assert!(tokenize("@").is_err());
    }

    #[test]
    fn test_comment() {
        let tokens = tokenize("let x = 2.0; // hello").unwrap();

        assert_eq!(tokens.len(), 5);
    }
    #[test]
    fn test_underscore_identifier() {
        let tokens = tokenize("let _temperature = 40.0;").unwrap();

        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("_temperature".to_string()),
                TokenKind::Equal,
                TokenKind::Number(40.0),
                TokenKind::Semicolon,
            ]
        );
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
}
