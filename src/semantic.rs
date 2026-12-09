use crate::ast::{Expr, Program, Statement};
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct SemanticAnalyzer {
    symbols: HashSet<String>,
}

impl SemanticAnalyzer {
    //for this part, define a new function
    pub fn new() -> Self {
        Self::default()
    }
    // here we analyze the expression for semantic analysis
    fn analyze_expr(&self, expr: &Expr) -> Result<(), String> {
        match expr {
            // if number then ok
            Expr::Number(_) => Ok(()),
            // find the identifier. check the errors. 
            Expr::Identifier(name) => {
                if self.symbols.contains(name) {
                    Ok(())
                } else {
                    Err(format!("Undefined variable: {}", name))
                }
            }
            // if negate then analyze the operand
            Expr::Negate(operand) => {
                self.analyze_expr(operand)
            }
            // if binary then analyze both left and right operands
            Expr::Binary { left, right, .. } => {
                self.analyze_expr(left)?;
                self.analyze_expr(right)
            }
        }
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), String> {
        self.symbols.clear();
        // find the statements. if matches then insert. 
        for statement in &program.statements {
            match statement {
                Statement::Let { name, value } => {
                    self.analyze_expr(value)?;
                    self.symbols.insert(name.clone());
                }

                Statement::Shout(expr) => {
                    self.analyze_expr(expr)?;
                }
            }
        }

        Ok(())
    }
}