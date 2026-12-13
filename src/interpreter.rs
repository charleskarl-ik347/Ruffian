use crate::ast::{BinaryOp, Expr, Program, Statement};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Interpreter {
    variables: HashMap<String, f64>,
}
// new function
impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }
    // making the function to evaluate
    fn evaluate(&self, expr: &Expr) -> Result<f64, String> {
        match expr {
            Expr::Number(value) => value.as_f64(),
            // find the identifier
            Expr::Identifier(name) => self
                .variables
                .get(name)
                .copied()
                .ok_or_else(|| format!("Undefined variable: {}", name)),
            // evaluate the negation
            Expr::Negate(operand) => Ok(-self.evaluate(operand)?),
            // for the binary operations, decide the orders,
            Expr::Binary { left, op, right } => {
                let left_value = self.evaluate(left)?;
                let right_value = self.evaluate(right)?;

                match op {
                    BinaryOp::Add => Ok(left_value + right_value),

                    BinaryOp::Subtract => Ok(left_value - right_value),

                    BinaryOp::Multiply => Ok(left_value * right_value),

                    BinaryOp::Divide => Ok(left_value / right_value),

                    BinaryOp::Modulo => Ok(left_value % right_value),
                }
            }
        }
    }
    // making the function to execute the statement
    fn execute_statement(&mut self, statement: &Statement) -> Result<Option<f64>, String> {
        match statement {
            Statement::Let { name, value } => {
                let result = self.evaluate(value)?;
                self.variables.insert(name.clone(), result);
                Ok(None)
            }
            Statement::Shout(expr) => {
                let result = self.evaluate(expr)?;
                Ok(Some(result))
            }
        }
    }
    //execution
    pub fn execute(&mut self, program: &Program) -> Result<Vec<f64>, String> {
        let mut outputs = Vec::new();

        for statement in &program.statements {
            if let Some(value) = self.execute_statement(statement)? {
                outputs.push(value);
            }
        }

        Ok(outputs)
    }
    //getting the variables
    pub fn get_variable(&self, name: &str) -> Option<f64> {
        self.variables.get(name).copied()
    }
}

//testcases
#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend;

    fn run(source: &str) -> Vec<f64> {
        let program = frontend::parse(source).unwrap();

        let mut interpreter = Interpreter::new();

        interpreter.execute(&program).unwrap()
    }

    // INT-001
    #[test]
    fn test_number() {
        assert_eq!(run("shout(42);"), vec![42.0]);
    }

    // INT-002
    #[test]
    fn test_addition() {
        assert_eq!(run("shout(2 + 3);"), vec![5.0]);
    }

    // INT-003
    #[test]
    fn test_subtraction() {
        assert_eq!(run("shout(7 - 3);"), vec![4.0]);
    }

    // INT-004
    #[test]
    fn test_multiplication() {
        assert_eq!(run("shout(2 * 3);"), vec![6.0]);
    }

    // INT-005
    #[test]
    fn test_division() {
        assert_eq!(run("shout(8 / 2);"), vec![4.0]);
    }

    // INT-006
    #[test]
    fn test_modulo() {
        assert_eq!(run("shout(10 % 3);"), vec![1.0]);
    }

    // INT-007
    #[test]
    fn test_negation() {
        assert_eq!(run("shout(-5);"), vec![-5.0]);
    }

    // INT-008
    #[test]
    fn test_precedence() {
        assert_eq!(run("shout(2 + 3 * 4);"), vec![14.0]);
    }

    // INT-009
    #[test]
    fn test_parentheses() {
        assert_eq!(run("shout((2 + 3) * 4);"), vec![20.0]);
    }

    // INT-010
    #[test]
    fn test_variable() {
        assert_eq!(run("let x = 42; shout(x);"), vec![42.0]);
    }

    // Full test
    #[test]
    fn test_kinetic_energy() {
        let source = r#"
            let mass = 2.0;
            let velocity = 3.0;
    
            let energy = 0.5 * mass * velocity * velocity;
    
            shout(energy);
        "#;

        assert_eq!(run(source), vec![9.0]);
    }
}
