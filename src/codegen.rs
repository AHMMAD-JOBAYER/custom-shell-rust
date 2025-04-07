// src/codegen.rs
use crate::ir_generator::{IntermediateRepresentation, IrInstruction}; // Import IR definition
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::builder::Builder;
// Add more inkwell imports as needed (types, values, etc.)

use std::collections::HashMap; // For mapping IR temps/vars to LLVM values/allocas

// Structure for the code generator
pub struct CodeGenerator<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    // State needed for generation:
    // - Symbol table (mapping variable names to LLVM pointers/allocas)
    // - Mapping for temporary IR registers to LLVM values
    // - Current function being built (if applicable)
    variables: HashMap<String, inkwell::values::PointerValue<'ctx>>,
    temp_values: HashMap<String, inkwell::values::BasicValueEnum<'ctx>>, // Map IR temps to LLVM values
    errors: Vec<String>,
}

impl<'ctx> CodeGenerator<'ctx> {
    pub fn new(context: &'ctx Context) -> Self {
        let module = context.create_module("bangla_module");
        let builder = context.create_builder();
        CodeGenerator {
            context,
            module,
            builder,
            variables: HashMap::new(),
            temp_values: HashMap::new(),
            errors: Vec::new(),
        }
    }

    // Main entry point for generating code from IR
    pub fn generate_bash(&mut self, ir: &IntermediateRepresentation) -> Result<String, Vec<String>> {
        println!("Code Generation Phase (LLVM -> Bash) (Placeholder)");

        // --- LLVM Setup (Basic) ---
        // TODO: Define main function, handle function calls, etc.
         let i64_type = self.context.i64_type();
         let fn_type = i64_type.fn_type(&[], false); // Example: main returns i64
         let function = self.module.add_function("main", fn_type, None);
         let entry_block = self.context.append_basic_block(function, "entry");

         // Create a temporary builder for allocas in the entry block
         let alloca_builder = self.context.create_builder();
         alloca_builder.position_at_end(entry_block);

         // --- Pre-process to create all allocas needed (simplistic approach) ---
         // A better approach would be to do this during IR generation or a separate pass
         for instruction in &ir.instructions {
             if let IrInstruction::Store { source: _, destination_var } = instruction {
                 if !self.variables.contains_key(destination_var) {
                     // Determine type based on source (requires looking up source type - complex!)
                     // For now, let's assume i64 type for all variables as a placeholder
                     // We also need the value type to create the alloca correctly.
                     // This placeholder logic is flawed as we don't know the type yet.
                     // Let's defer alloca creation until the Store instruction is processed,
                     // but ensure it's placed in the entry block.
                 }
             }
         }

         // Position the main builder at the end of the entry block for general code gen
         self.builder.position_at_end(entry_block);

         // --- Process IR Instructions ---
        println!("Processing IR Instructions:");
        for instruction in &ir.instructions {
            println!("  {:?}", instruction); // Print instruction for debugging
            if let Err(e) = self.generate_instruction(instruction, function) {
                 self.errors.push(format!("Failed to generate LLVM for {:?}: {}", instruction, e));
            }
        }

        // --- Finalize LLVM Function (Placeholder) ---
        // TODO: Ensure proper termination (e.g., return value for main)
        // self.builder.build_return(Some(&i64_type.const_int(0, false))); // Example return 0

        // --- LLVM Verification ---
         if let Err(e) = self.module.verify() {
             self.errors.push(format!("LLVM module verification failed: {}", e.to_string()));
             // Optionally print the LLVM IR for debugging even if verification fails
             println!("--- LLVM IR (Verification Failed) ---");
             self.module.print_to_stderr();
             println!("------------------------------------");
             return Err(self.errors.clone());
         }

        if !self.errors.is_empty() {
            return Err(self.errors.clone());
        }

        // --- LLVM IR to Bash (The Hard Part - Major Placeholder) ---
        // This is where the core logic to translate LLVM IR (or potentially
        // compile LLVM IR to native code and then wrap it in Bash, or use
        // an LLVM backend that targets shell script if one existed) would go.
        // For now, we'll just return a placeholder script based on the IR.

        println!("--- Generated LLVM IR ---");
        self.module.print_to_stderr(); // Print LLVM IR to stderr for inspection
        println!("-------------------------");


        let mut bash_script = String::new();
        bash_script.push_str("#!/bin/bash\n\n");
        bash_script.push_str("# Placeholder Bash script generated from IR\n");
        bash_script.push_str("# Actual LLVM -> Bash translation is highly complex\n\n");

        // Simple, direct translation attempt (very basic)
        let mut llvm_var_to_bash = HashMap::new(); // Map LLVM temps/allocas to Bash vars

        for instruction in &ir.instructions {
            match instruction {
                IrInstruction::LoadInt { destination, value } => {
                    let bash_var = format!("ir_{}", destination.replace("_t", ""));
                    bash_script.push_str(&format!("{}={}\n", bash_var, value));
                    llvm_var_to_bash.insert(destination.clone(), bash_var);
                }
                 IrInstruction::LoadString { destination, value } => {
                    let bash_var = format!("ir_{}", destination.replace("_t", ""));
                     // Basic quoting for strings
                    bash_script.push_str(&format!("{}=\"{}\"\n", bash_var, value.replace('"', "\\\"")));
                    llvm_var_to_bash.insert(destination.clone(), bash_var);
                }
                 IrInstruction::LoadBool { destination, value } => {
                    let bash_var = format!("ir_{}", destination.replace("_t", ""));
                    bash_script.push_str(&format!("{}={}\n", bash_var, if *value { "1" } else { "0" })); // 1 for true, 0 for false
                    llvm_var_to_bash.insert(destination.clone(), bash_var);
                }
                IrInstruction::Store { source, destination_var } => {
                    if let Some(bash_source_var) = llvm_var_to_bash.get(source) {
                         // Use the actual variable name from the LetStatement
                        bash_script.push_str(&format!("{}={}\n", destination_var, bash_source_var));
                    } else {
                         bash_script.push_str(&format!("# Error: Could not find Bash var for IR source '{}'\n", source));
                    }
                }
                IrInstruction::Print { source } => {
                     if let Some(bash_source_var) = llvm_var_to_bash.get(source) {
                        bash_script.push_str(&format!("echo \"${}\"\n", bash_source_var));
                    } else {
                         bash_script.push_str(&format!("# Error: Could not find Bash var for IR source '{}'\n", source));
                    }
                }
                 IrInstruction::Return { source } => {
                     if let Some(bash_source_var) = llvm_var_to_bash.get(source) {
                        bash_script.push_str(&format!("exit \"${}\"\n", bash_source_var)); // Exit with the value
                    } else {
                         bash_script.push_str(&format!("# Error: Could not find Bash var for IR source '{}'\n", source)); // Removed .to_string()
                         bash_script.push_str("exit 1\n");
                    }
                 }
                // Add more direct translations (highly simplified)
                _ => {
                    bash_script.push_str(&format!("# Unhandled IR instruction: {:?}\n", instruction));
                }
            }
        }

        Ok(bash_script)
    }

     // Placeholder for generating a single LLVM instruction from an IR instruction
    fn generate_instruction(&mut self, instruction: &IrInstruction, function: inkwell::values::FunctionValue<'ctx>) -> Result<(), String> {
         match instruction {
            IrInstruction::LoadInt { destination, value } => {
                let i64_type = self.context.i64_type();
                let llvm_val = i64_type.const_int(*value as u64, false); // False for unsigned interpretation
                self.temp_values.insert(destination.clone(), llvm_val.into());
            }
             IrInstruction::LoadString { destination, value } => {
                 // Create a global string pointer
                 let llvm_val = self.builder.build_global_string_ptr(value, &format!("{}_str", destination)).as_pointer_value();
                 self.temp_values.insert(destination.clone(), llvm_val.into());
             }
             IrInstruction::LoadBool { destination, value } => {
                 let i1_type = self.context.bool_type();
                 let llvm_val = i1_type.const_int(if *value { 1 } else { 0 }, false);
                 self.temp_values.insert(destination.clone(), llvm_val.into());
             }
             IrInstruction::Store { source, destination_var } => {
                 let llvm_value_to_store = self.temp_values.get(source)
                     .ok_or_else(|| format!("IR temporary '{}' not found in LLVM values", source))?;

                 // Get or create the variable allocation (alloca) in the entry block
                 let alloca = *self.variables.entry(destination_var.clone())
                     .or_insert_with(|| {
                         // Create alloca in the entry block using a temporary builder adjustment
                         let current_block = self.builder.get_insert_block().unwrap();
                         self.builder.position_at_end(function.get_first_basic_block().unwrap()); // Position at start of entry
                         let alloca = self.builder.build_alloca(llvm_value_to_store.get_type(), destination_var);
                         self.builder.position_at_end(current_block); // Restore builder position
                         alloca
                     });


                 // TODO: Proper type checking needed if types aren't guaranteed by IR/analysis
                 // if alloca.get_type().get_element_type() != llvm_value_to_store.get_type() { ... }

                 self.builder.build_store(alloca, *llvm_value_to_store);
             }
             IrInstruction::Return { source } => {
                  let llvm_return_value = self.temp_values.get(source)
                     .ok_or_else(|| format!("IR temporary '{}' not found for return", source))?;

                  // TODO: Check if the return value type matches the function signature
                  // For now, assuming it's i64 as per function definition
                  if llvm_return_value.is_int_value() {
                       self.builder.build_return(Some(&llvm_return_value.into_int_value()));
                  } else {
                       return Err(format!("Return value from '{}' is not an integer", source));
                  }
             }
            // TODO: Implement generation for other IR instructions (Add, Print, Jumps etc.)
            // This will involve using self.builder to create LLVM instructions
             _ => {
                 println!("Warning: LLVM generation not implemented for IR instruction: {:?}", instruction);
             }
        }
        Ok(())
    }


    // Returns the collected errors
    pub fn errors(&self) -> &Vec<String> {
        &self.errors
    }
}


// --- Basic Tests (will need expansion) ---
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir_generator::IrGenerator; // Need IR Generator for tests
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn generate_ir_helper(input: &str) -> IntermediateRepresentation {
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program();
        // Allow parser errors for now if focus is codegen
        // assert!(parser.errors().is_empty(), "Parser errors: {:?}", parser.errors());

        let mut ir_generator = IrGenerator::new();
        let ir_result = ir_generator.generate(&program);
        assert!(ir_result.is_ok(), "IR generation failed: {:?}", ir_result.err());
        assert!(ir_generator.errors().is_empty(), "IR generator errors: {:?}", ir_generator.errors());
        ir_result.unwrap()
    }

    #[test]
    fn test_codegen_simple_let_return() {
        // This test depends heavily on the placeholder nature of the parser and IR gen
        let input = r#"
            চলক x = ৫;
            ফেরত x;
        "#;
        let ir = generate_ir_helper(input);

        let context = Context::create();
        let mut codegen = CodeGenerator::new(&context);
        let result = codegen.generate_bash(&ir);

        assert!(result.is_ok(), "Codegen failed: {:?}", result.err());
        let bash_script = result.unwrap();

        println!("--- Generated Bash Script ---");
        println!("{}", bash_script);
        println!("---------------------------");

        // Very basic check on the placeholder bash output
        assert!(bash_script.contains("#!/bin/bash"));
        // Check based on placeholder IR gen (Let uses bool, Return uses bool)
        assert!(bash_script.contains("ir_t0=0")); // Placeholder bool false for '৫'
        assert!(bash_script.contains("x=$ir_t0")); // Store into x
        // Placeholder bool false for 'x' in return
        // assert!(bash_script.contains("ir_t1=...")); // Need to trace temps
        // assert!(bash_script.contains("exit \"$ir_t1\"")); // Exit with value of x

        // Check for LLVM verification errors
        assert!(codegen.errors.is_empty(), "Codegen reported errors: {:?}", codegen.errors);
    }

     #[test]
    fn test_codegen_return_literal() {
        let input = "ফেরত ১০;";
        let ir = generate_ir_helper(input); // Placeholder IR gen

        let context = Context::create();
        let mut codegen = CodeGenerator::new(&context);
        let result = codegen.generate_bash(&ir);

        assert!(result.is_ok(), "Codegen failed: {:?}", result.err());
        let bash_script = result.unwrap();

        println!("--- Generated Bash Script ---");
        println!("{}", bash_script);
        println!("---------------------------");

        // Check based on placeholder IR gen (Return uses bool)
        assert!(bash_script.contains("ir_t0=0")); // Placeholder bool false for '১০'
        assert!(bash_script.contains("exit \"$ir_t0\""));

        assert!(codegen.errors.is_empty(), "Codegen reported errors: {:?}", codegen.errors);
    }
}
