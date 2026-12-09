use std::collections::HashMap;
use std::env;
use std::fs;
use semantic::SemanticAnalyzer;
mod ast;
mod frontend;
mod interpreter;
mod lexer;
mod parser;
mod semantic;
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
//put the read file out of the main function
fn run_file(filename: &str) -> Result<(), String> {
    let source = fs::read_to_string(filename)
        .map_err(|error| format!("Cannot read '{}': {}", filename, error))?;

    // Frontend
    let program = frontend::parse(&source)?;

    // Semantic analysis 
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(&program)?;

    // Interpreter
    let mut interpreter = interpreter::Interpreter::new();
    let outputs = interpreter.execute(&program)?;

    // Display results
    for value in outputs {
        println!("{value}");
    }

    Ok(())
}

fn inspect_ast(path: &str) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|error| format!("RuffianError: Cannot read '{}': {}", path, error))?;

    let program = frontend::parse(&source)?;

    println!("{:#?}", program);

    Ok(())
}
//break into tokens
fn inspect_tokens(path: &str) -> Result<(), String> {
    // read the strings
    let source = fs::read_to_string(path)
        .map_err(|error| format!("RuffianError: Cannot read '{}': {}", path, error))?;

    let tokens = lexer::tokenize(&source)?;

    println!("--- Ruffian tokens ---");

    for token in tokens {
        println!("{token:?}");
    }

    println!("----------------------");

    Ok(())
}

//for the command line
fn print_usage() {
    println!( "Ruffian Programming Language v{}",env!("CARGO_PKG_VERSION"));
    println!();
    println!("USAGE:");
    println!("    ruffian <filename.rf>");
    println!("    ruffian --ast <filename.rf>");
    println!("    ruffian --tokens <filename.rf>");
    println!("    ruffian --version");
    println!("    ruffian --help");
    println!("    ruffian --check <filename.rf>");
}

// Perform semantic analysis without execution
fn check_file(filename: &str) -> Result<(), String> {
    let source = fs::read_to_string(filename)
        .map_err(|error| format!("Cannot read '{}': {}", filename, error))?;

    // Frontend
    let program = frontend::parse(&source)?;

    // Semantic analysis
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(&program)?;

    println!("Semantic analysis passed: {filename}");

    Ok(())
}
fn main() {
    //collect the arguments from the command line
    let args: Vec<String> = env::args().collect();
    
    let result = match args.as_slice() {
        // No arguments
        [_] => {
            print_usage();
            Ok(())
        }

        // Help
        [_, flag] if flag == "--help" || flag == "-h" => {
            print_usage();
            Ok(())
        }

        // Version
        [_, flag] if flag == "--version" || flag == "-V" => {
            println!("Ruffian v{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        // Semantic analysis
        [_, flag, path] if flag == "--check" => check_file(path),
        // Inspect AST
        [_, flag, path] if flag == "--ast" => inspect_ast(path),

        // Inspect tokens
        [_, flag, path] if flag == "--tokens" => inspect_tokens(path),

        // Execute source file
        [_, path] if !path.starts_with('-') => run_file(path),

        // Invalid arguments
        _ => {
            print_usage();
            Err("Invalid command-line arguments".to_string())
        }
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)] // new batch of tests
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        let program = frontend::parse("shout(2.0 + 3.0);").unwrap();

        let mut interpreter = interpreter::Interpreter::new();

        assert_eq!(interpreter.execute(&program).unwrap(), vec![5.0]);
    }

    #[test]
    fn test_variable_lookup() {
        let program = frontend::parse("let x = 42.0; shout(x);").unwrap();

        let mut interpreter = interpreter::Interpreter::new();

        interpreter.execute(&program).unwrap();

        assert_eq!(interpreter.get_variable("x"), Some(42.0));
    }

    #[test]
    fn test_undefined_variable() {
        let program = frontend::parse("shout(unknown);").unwrap();

        let mut interpreter = interpreter::Interpreter::new();

        assert!(interpreter.execute(&program).is_err());
    }

    #[test]
    fn test_missing_semicolon() {
        assert!(frontend::parse("let x = 2.0").is_err());
    }
}
