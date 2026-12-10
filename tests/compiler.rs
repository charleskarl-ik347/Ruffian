use std::fs;
use std::process::Command;

fn compare_backends(name: &str, source: &str) {
    //put complier in the cargo bin
    let compiler = env!("CARGO_BIN_EXE_ruffian");
    //set the directory to temp
    let directory = std::env::temp_dir().join(format!("ruffian_{}_{}", std::process::id(), name));
    // filesystem create directory
    fs::create_dir_all(&directory).unwrap();

    let source_path = directory.join("test.rf");
    let executable_path = directory.join("test");

    fs::write(&source_path, source).unwrap();

    // Run interpreter
    let interpreted = Command::new(compiler).arg(&source_path).output().unwrap();

    assert!(
        interpreted.status.success(),
        "{}",
        String::from_utf8_lossy(&interpreted.stderr)
    );

    // Build native executable
    let compiled = Command::new(compiler)
        .arg("--build")
        .arg(&source_path)
        .output()
        .unwrap();

    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    // Run native executable
    let native = Command::new(&executable_path).output().unwrap();

    assert!(
        native.status.success(),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    let interpreted_text = String::from_utf8(interpreted.stdout).unwrap();
    let native_text = String::from_utf8(native.stdout).unwrap();
    let interpreted_values: Vec<f64> = interpreted_text
        .lines()
        .map(|line| line.trim().parse::<f64>().unwrap())
        .collect();
    let native_values: Vec<f64> = native_text
        .lines()
        .map(|line| line.trim().parse::<f64>().unwrap())
        .collect();
    assert_eq!(
        interpreted_values.len(),
        native_values.len(),
        "Different number of output values"
    );
    for (interpreted, native) in interpreted_values.iter().zip(native_values.iter()) {
        assert_eq!(
            interpreted.to_bits(),
            native.to_bits(),
            "Backend numerical mismatch: \
         interpreter={interpreted}, native={native}"
        );
    }
    // Clean up generated files
    fs::remove_dir_all(&directory).unwrap();
}

fn compare_rejections(name: &str, source: &str) {
    let compiler = env!("CARGO_BIN_EXE_ruffian");
    let directory =
        std::env::temp_dir().join(format!("ruffian_reject_{}_{}", std::process::id(), name));
    fs::create_dir_all(&directory).unwrap();
    let source_path = directory.join("test.rf");
    let executable_path = directory.join("test");

    fs::write(&source_path, source).unwrap();

    // Test interpreter rejection
    let interpreted = Command::new(compiler).arg(&source_path).output().unwrap();

    assert!(
        !interpreted.status.success(),
        "Interpreter accepted an invalid program"
    );

    // Test compiler rejection
    let compiled = Command::new(compiler)
        .arg("--build")
        .arg(&source_path)
        .output()
        .unwrap();

    assert!(
        !compiled.status.success(),
        "Compiler accepted an invalid program"
    );

    // Ensure no executable was generated
    assert!(
        !executable_path.exists(),
        "Compiler generated an executable for an invalid program"
    );

    // Ensure both backends report the same error
    assert_eq!(
        interpreted.stderr, compiled.stderr,
        "Backend error messages differ"
    );

    fs::remove_dir_all(&directory).unwrap();
}
// for float assertion
fn assert_float_equal(actual: f64, expected: f64) {
    // Handle all equalities
    if actual == expected {
        return;
    }

    // Handle NaN.
    if actual.is_nan() && expected.is_nan() {
        return;
    }

    assert!(
        actual.is_finite() && expected.is_finite(),
        "Non-finite values differ: {actual} != {expected}"
    );

    let abs_tol: f64 = 1e-15;
    let rel_tol: f64 = 1e-12;

    let difference = (actual - expected).abs();
    let scale = actual.abs().max(expected.abs());

    assert!(
        difference <= abs_tol.max(rel_tol * scale),
        "Floating-point mismatch: actual={actual}, \
         expected={expected}, difference={difference}"
    );
}

//suggest naming from previous.
#[cfg(test)]
mod tests {
    use super::*;
    // COMP-001
    #[test]
    fn test_addition() {
        compare_backends("addition", "shout(2 + 3);");
    }

    // COMP-002
    #[test]
    fn test_subtraction() {
        compare_backends("subtraction", "shout(10 - 3);");
    }

    // COMP-003
    #[test]
    fn test_multiplication() {
        compare_backends("multiplication", "shout(6 * 7);");
    }

    // COMP-004
    #[test]
    fn test_division() {
        compare_backends("division", "shout(10 / 2);");
    }

    // COMP-005
    #[test]
    fn test_modulo() {
        compare_backends("modulo", "shout(390 % 360);");
    }

    // COMP-006
    #[test]
    fn test_negation() {
        compare_backends("negation", "shout(-42);");
    }

    // COMP-007
    #[test]
    fn test_precedence() {
        compare_backends("precedence", "shout(2 + 3 * 4);");
    }

    // COMP-008
    #[test]
    fn test_parentheses() {
        compare_backends("parentheses", "shout((2 + 3) * 4);");
    }

    // COMP-009
    #[test]
    fn test_variables() {
        compare_backends(
            "variables",
            r#"
            let x = 10;
            let y = 20;
            shout(x + y);
        "#,
        );
    }

    // COMP-010
    #[test]
    fn test_multiple_statements() {
        compare_backends(
            "multiple",
            r#"
            let x = 390;
            let y = 360;
            let z = x % y;
    
            shout(z);
            shout(z * 2);
            shout(-z);
        "#,
        );
    }
    // COMP-011
    #[test]
    fn test_undefined_variable() {
        compare_rejections("undefined_variable", "shout(x);");
    }

    // COMP-012
    #[test]
    fn test_missing_semicolon() {
        compare_rejections("missing_semicolon", "let x = 10");
    }

    // COMP-013
    #[test]
    fn test_missing_parenthesis() {
        compare_rejections("missing_parenthesis", "shout(10;");
    }

    // COMP-014
    #[test]
    fn test_invalid_expression() {
        compare_rejections("invalid_expression", "shout(2 + );");
    }

    // COMP-015
    #[test]
    fn test_invalid_character() {
        compare_rejections("invalid_character", "shout(10 @ 2);");
    }

    // COMP-016
    #[test]
    fn test_variable_before_declaration() {
        compare_rejections(
            "before_declaration",
            r#"
                shout(x);
                let x = 10;
            "#,
        );
    }

    // COMP-017
    #[test]
    fn test_self_reference() {
        compare_rejections("self_reference", "let x = x + 1;");
    }

    // COMP-018
    #[test]
    fn test_missing_initializer() {
        compare_rejections("missing_initializer", "let x = ;");
    }
    // COMP-019
    #[test]
    fn test_decimal_addition() {
        compare_backends("decimal_addition", "shout(0.1 + 0.2);");
    }

    // COMP-020
    #[test]
    fn test_fractional_division() {
        compare_backends("fractional_division", "shout(1 / 3);");
    }

    // COMP-021
    #[test]
    fn test_decimal_multiplication() {
        compare_backends("decimal_multiplication", "shout(0.1 * 0.2);");
    }

    // COMP-022
    #[test]
    fn test_fractional_modulo() {
        compare_backends("fractional_modulo", "shout(5.5 % 2.0);");
    }

    // COMP-023
    #[test]
    fn test_negative_modulo() {
        compare_backends("negative_modulo", "shout(-5 % 3);");
    }

    // COMP-024
    #[test]
    fn test_small_numbers() {
        compare_backends("small_numbers", "shout(0.00000001 * 0.00000001);");
    }

    // COMP-025
    #[test]
    fn test_large_numbers() {
        compare_backends("large_numbers", "shout(1000000000 * 1000000000);");
    }

    // COMP-026
    #[test]
    fn test_numerical_cancellation() {
        compare_backends("cancellation", "shout((0.1 + 0.2) - 0.3);");
    }

    // COMP-027
    #[test]
    fn test_energy_calculation() {
        compare_backends(
            "kinetic_energy",
            r#"
                let m = 2.5;
                let v = 12.3;
                let e = 0.5 * m * v * v;
    
                shout(e);
            "#,
        );
    }

    // COMP-028
    #[test]
    fn test_analytical_reference() {
        assert_float_equal(0.1 + 0.2, 0.3);
    }
}
