use std::path::Path;
use std::process::Command;

pub fn compile_native(ir_path: &Path, output_path: &Path) -> Result<(), String> {
    //making the output to matchj the command clang -o output_path ir_path
    let output = Command::new("clang")
        .arg(ir_path)
        .arg("-o")
        .arg(output_path)
        .output()
        .map_err(|error| format!("Failed to execute Clang: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Clang failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

//testcases.
#[cfg(test)]
mod tests {
    use super::*;

    // NATIVE-001
    #[test]
    fn test_missing_ir_file() {
        let result = compile_native(Path::new("nonexistent.ll"), Path::new("nonexistent_output"));

        assert!(result.is_err());
    }
}
