use crate::ast::{BinaryOp, Expr, Program, Statement};

use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::targets::TargetMachine;
use inkwell::values::FloatValue;

use std::collections::HashMap;

pub struct CodeGenerator<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,

    variables: HashMap<String, FloatValue<'ctx>>,
}

impl<'ctx> CodeGenerator<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        let module = context.create_module(module_name);

        // Set the host target triple
        module.set_triple(&TargetMachine::get_default_triple());

        Self {
            context,
            module,
            builder: context.create_builder(),
            variables: HashMap::new(),
        }
    }

    fn generate_expr(&self, expr: &Expr) -> Result<FloatValue<'ctx>, String> {
        match expr {
            // Numerical constants
            Expr::Number(value) => {
                let number = value.as_f64()?;

                Ok(self.context.f64_type().const_float(number))
            }
            // Variable lookup
            Expr::Identifier(name) => self
                .variables
                .get(name)
                .copied()
                .ok_or_else(|| format!("Undefined variable: {name}")),

            // Unary negation
            Expr::Negate(operand) => {
                let value = self.generate_expr(operand)?;

                self.builder
                    .build_float_neg(value, "negtmp")
                    .map_err(|error| error.to_string())
            }

            // Binary expressions
            Expr::Binary { left, op, right } => {
                let left_value = self.generate_expr(left)?;
                let right_value = self.generate_expr(right)?;

                match op {
                    BinaryOp::Add => {
                        self.builder
                            .build_float_add(left_value, right_value, "addtmp")
                    }

                    BinaryOp::Subtract => {
                        self.builder
                            .build_float_sub(left_value, right_value, "subtmp")
                    }

                    BinaryOp::Multiply => {
                        self.builder
                            .build_float_mul(left_value, right_value, "multmp")
                    }

                    BinaryOp::Divide => {
                        self.builder
                            .build_float_div(left_value, right_value, "divtmp")
                    }

                    BinaryOp::Modulo => {
                        self.builder
                            .build_float_rem(left_value, right_value, "remtmp")
                    }
                }
                .map_err(|error| error.to_string())
            }
        }
    }
    fn generate_shout(&self, expr: &Expr) -> Result<(), String> {
        let value = self.generate_expr(expr)?;

        // Obtain or declare printf
        let printf = match self.module.get_function("printf") {
            Some(function) => function,

            None => {
                let ptr_type = self.context.ptr_type(inkwell::AddressSpace::default());

                let printf_type = self.context.i32_type().fn_type(&[ptr_type.into()], true);

                self.module.add_function("printf", printf_type, None)
            }
        };

        // Create the output format
        let format = self
            .builder
            .build_global_string_ptr("%.17g\n", "fmt")
            .map_err(|error| error.to_string())?;

        // Generate the printf call
        self.builder
            .build_call(
                printf,
                &[format.as_pointer_value().into(), value.into()],
                "printtmp",
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    }
    fn generate_statement(&mut self, statement: &Statement) -> Result<(), String> {
        match statement {
            Statement::Let { name, value } => {
                let result = self.generate_expr(value)?;

                self.variables.insert(name.clone(), result);

                Ok(())
            }

            Statement::Shout(expr) => self.generate_shout(expr),
        }
    }
    pub fn generate_program(&mut self, program: &Program) -> Result<(), String> {
        // Define the main function
        let i32_type = self.context.i32_type();

        let fn_type = i32_type.fn_type(&[], false);

        let function = self.module.add_function("main", fn_type, None);

        // Create the entry basic block
        let entry = self.context.append_basic_block(function, "entry");

        // Position the instruction builder
        self.builder.position_at_end(entry);

        // Generate all statements
        for statement in &program.statements {
            self.generate_statement(statement)?;
        }

        // Return exit code 0
        let zero = i32_type.const_int(0, false);

        self.builder
            .build_return(Some(&zero))
            .map_err(|error| error.to_string())?;

        // Verify the generated LLVM module
        self.module.verify().map_err(|error| error.to_string())?;

        Ok(())
    }
    // Return LLVM IR as a string
    pub fn get_ir(&self) -> String {
        self.module.print_to_string().to_string()
    }

    // Save LLVM IR to a file
    pub fn write_ir(&self, path: &std::path::Path) -> Result<(), String> {
        self.module
            .print_to_file(path)
            .map_err(|error| error.to_string())
    }
}

pub fn experiment() -> Result<(), String> {
    // Create the LLVM context
    let context = Context::create();
    // Create the LLVM module
    let module = context.create_module("ruffian");
    // Create an instruction builder
    let builder = context.create_builder();
    // Define the return type
    let i32_type = context.i32_type();
    // Define the function signature
    let fn_type = i32_type.fn_type(&[], false);
    // Create the function
    let function = module.add_function("main", fn_type, None);
    // Create the entry block
    let entry = context.append_basic_block(function, "entry");
    builder.position_at_end(entry);
    // Create a constant
    let value = i32_type.const_int(42, false);
    // Generate the return instruction
    builder
        .build_return(Some(&value))
        .map_err(|error| error.to_string())?;
    // Verify LLVM IR
    module.verify().map_err(|error| error.to_string())?;
    // Display the generated LLVM IR
    println!("{}", module.print_to_string().to_string());
    Ok(())
}
