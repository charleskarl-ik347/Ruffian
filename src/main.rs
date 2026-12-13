use semantic::SemanticAnalyzer;
use std::env;
use std::fs;
mod ast;
mod codegen;
mod frontend;
mod interpreter;
mod lexer;
mod literal;
mod parser;
mod semantic;
mod symbol;
mod type_inference;
mod type_rules;
mod types;
//put the read file out of the main function
fn run_file(filename: &str) -> Result<(), String> {
    let program = load_program(filename)?;

    let mut interpreter = interpreter::Interpreter::new();
    let outputs = interpreter.execute(&program)?;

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
    println!(
        "Ruffian Programming Language v{}",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("USAGE:");
    println!("    ruffian <filename.rf>");
    println!("    ruffian --ast <filename.rf>");
    println!("    ruffian --tokens <filename.rf>");
    println!("    ruffian --version");
    println!("    ruffian --help");
    println!("    ruffian --check <filename.rf>");
    println!("    ruffian --llvm-test");
    println!("    ruffian --emit-ir <filename.rf>");
    println!("    ruffian --build <filename.rf>");
}

// Perform semantic analysis without execution
fn check_file(filename: &str) -> Result<(), String> {
    load_program(filename)?;

    println!("Semantic analysis passed: {filename}");

    Ok(())
}
fn emit_ir(filename: &str) -> Result<(), String> {
    let program = load_program(filename)?;

    let context = inkwell::context::Context::create();

    let mut generator = codegen::llvm::CodeGenerator::new(&context, filename);

    generator.generate_program(&program)?;

    let output_path = std::path::Path::new(filename).with_extension("ll");

    generator.write_ir(&output_path)?;

    println!("{}", generator.get_ir());
    println!("LLVM IR generated: {}", output_path.display());

    Ok(())
}

fn build_file(filename: &str) -> Result<(), String> {
    use inkwell::context::Context;
    use std::path::Path;

    // Validate source extension
    let source_path = Path::new(filename);

    if source_path.extension().and_then(|s| s.to_str()) != Some("rf") {
        return Err("Expected a .rf source file".to_string());
    }

    // Shared frontend and semantic analysis
    let program = load_program(filename)?;

    // Initialize LLVM
    let context = Context::create();

    let mut generator = codegen::llvm::CodeGenerator::new(&context, filename);

    // Generate and verify LLVM IR
    generator.generate_program(&program)?;

    // Define output paths
    let ir_path = source_path.with_extension("ll");
    let output_path = source_path.with_extension("");

    // Export LLVM IR
    generator.write_ir(&ir_path)?;

    println!("LLVM IR: {}", ir_path.display());

    // Compile native executable
    codegen::native::compile_native(&ir_path, &output_path)?;

    println!("Executable: {}", output_path.display());

    Ok(())
}
fn load_program(filename: &str) -> Result<ast::Program, String> {
    let source = fs::read_to_string(filename)
        .map_err(|error| format!("Cannot read '{}': {}", filename, error))?;

    // Lexical and syntactic analysis
    let program = frontend::parse(&source)?;

    // Semantic analysis
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(&program)?;

    Ok(program)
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
        //LLVM codegen test
        [_, flag] if flag == "--llvm-test" => codegen::llvm::experiment(),
        [_, flag, path] if flag == "--emit-ir" => emit_ir(path),
        [_, flag, path] if flag == "--build" => build_file(path),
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
