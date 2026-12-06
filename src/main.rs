use std::collections::HashMap;
use std::env;
use std::fs;
mod ast;
mod lexer;
mod parser;
type Variables = HashMap<String, f64>;
// make the definitions for the errors
struct RuffianError {
    line: usize,
    column: usize,
    code: &'static str,
    message: String,
    source_line: String,
    span_length: usize,
    hint: &'static str,
}
fn evaluate(expression: &str, variables: &Variables) -> Result<f64, String> {
    //here trim the expression
    let expression = expression.trim();
    //the addition, invented
    if let Some((left, right)) = expression.split_once('+') {
        return Ok(evaluate(left, variables)? + evaluate(right, variables)?);
    }
    //return the number if it is a number
    if let Ok(number) = expression.parse::<f64>() {
        return Ok(number);
    }
    variables
        .get(expression)
        .copied()
        .ok_or_else(|| format!("Unknown expression: {expression}"))
}
//interpret the source code
fn interpret(source: &str) -> Result<(), RuffianError> {
    let mut variables = Variables::new();

    for (index, line) in source.lines().enumerate() {
        let line_number = index + 1;
        // Remove comments.
        let line = line.split("//").next().unwrap().trim();
        // Ignore empty lines.
        if line.is_empty() {
            continue;
        }
        // Require a semicolon.
        let Some(statement) = line.strip_suffix(';') else {
            return Err(RuffianError {
                line: line_number,
                column: line.len() + 1,
                code: "R0101",
                message: "Missing semicolon `;`".to_string(),
                source_line: line.to_string(),
                span_length: 1,
                hint: "Add `;` at the end of this statement.",
            });
        };
        let statement = statement.trim();
        // Variable declaration.
        if let Some(rest) = statement.strip_prefix("let ") {
            let Some((name, expression)) = rest.split_once('=') else {
                return Err(RuffianError {
                    line: line_number,
                    column: line.len() + 1,
                    code: "R0102",
                    message: "Invalid variable declaration".to_string(),
                    source_line: line.to_string(),
                    span_length: 1,
                    hint: "Use the format `let name = value;`",
                });
            };

            let name = name.trim();
            let value = evaluate(expression, &variables).map_err(|message| {
                make_error(
                    line_number,
                    line,
                    "R0001",
                    message,
                    "Check that the variable was declared before use.",
                )
            })?;

            variables.insert(name.to_string(), value);
        }
        // Print expression.
        else if let Some(rest) = statement.strip_prefix("shout(") {
            let Some(expression) = rest.strip_suffix(')') else {
                return Err(RuffianError {
                    line: line_number,
                    column: line.len() + 1,
                    code: "R0103",
                    message: "Missing closing parenthesis".to_string(),
                    source_line: line.to_string(),
                    span_length: 1,
                    hint: "Add a closing parenthesis `)`",
                });
            };

            let value = evaluate(expression, &variables).map_err(|message| {
                make_error(
                    line_number,
                    line,
                    "R0001",
                    message,
                    "Check that the variable was declared before use.",
                )
            })?;
            println!("{value}");
        } else {
            return Err(make_error(
                line_number,
                line,
                "R0104",
                format!("Unknown statement: {statement}"),
                "Use a supported statement such as `let` or `shout`.",
            ));
        }
    }
    Ok(())
}

//small helper.
fn make_error(
    line: usize,
    source_line: &str,
    code: &'static str,
    message: String,
    hint: &'static str,
) -> RuffianError {
    RuffianError {
        line,
        column: 1,
        code,
        message,
        source_line: source_line.to_string(),
        span_length: 1,
        hint,
    }
}

//added a report error message like the rust complier.
fn report_error(
    filename: &str,
    line_number: usize,
    column: usize,
    code: &str,
    message: &str,
    source_line: &str,
    span_length: usize,
    hint: &str,
) {
    eprintln!("error[{code}]: Uwah~! {message}");
    eprintln!("  --> {filename}:{line_number}:{column}");
    eprintln!("   |");
    eprintln!("{line_number:>3} | {source_line}");

    let padding = " ".repeat(column.saturating_sub(1));
    let underline = "^".repeat(span_length.max(1));

    eprintln!("    | {padding}{underline}");
    eprintln!("    |");
    eprintln!("    = hint: {hint}");
}

fn main() {
    //collect the arguments from the command line
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: ruffian <filename.rf>");
        return;
    }
    let filename = &args[1];
    //finding the file name
    let source = match fs::read_to_string(filename) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("File error: {error}");
            return;
        }
    };
    match lexer::tokenize(&source) {
        Ok(tokens) => {
            println!("--- Ruffian tokens ---");

            for token in tokens {
                println!("{token:?}");
            }

            println!("----------------------");
        }
        Err(message) => {
            eprintln!("Lexer error: {message}");
            std::process::exit(1);
        }
    }
    //if interpretation error
    if let Err(error) = interpret(&source) {
        report_error(
            filename,
            error.line,
            error.column,
            error.code,
            &error.message,
            &error.source_line,
            error.span_length,
            error.hint,
        );

        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        let variables = Variables::new();

        let result = evaluate("2.0 + 3.0", &variables);

        assert_eq!(result.unwrap(), 5.0);
    }

    #[test]
    fn test_variable_lookup() {
        let mut variables = Variables::new();
        variables.insert("x".to_string(), 42.0);

        let result = evaluate("x", &variables);

        assert_eq!(result.unwrap(), 42.0);
    }

    #[test]
    fn test_undefined_variable() {
        let variables = Variables::new();

        let result = evaluate("unknown", &variables);

        assert!(result.is_err());
    }

    #[test]
    fn test_missing_semicolon() {
        let result = interpret("let x = 2.0");

        match result {
            Err(error) => assert_eq!(error.code, "R0101"),
            Ok(()) => panic!("Expected a missing-semicolon error"),
        }
    }
}
