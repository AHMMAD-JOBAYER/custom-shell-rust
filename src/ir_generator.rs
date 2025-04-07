// src/ir_generator.rs
use crate::parser::{Program, Statement, Expression}; // Removed unused Identifier
// use crate::lexer::TokenType; // Removed unused TokenType (commented out for now)

// --- Intermediate Representation (IR) Definition (Placeholder) ---
// This will likely become more complex, involving basic blocks, instructions, etc.
// For now, let's represent it as a simple sequence of operations.

#[derive(Debug, Clone, PartialEq)]
pub enum IrInstruction {
    // Example Instructions (will need significant expansion)
    LoadInt { destination: String, value: i64 },
    LoadString { destination: String, value: String },
    LoadBool { destination: String, value: bool },
    Store { source: String, destination_var: String }, // Store value from 'source' register/temp into variable 'destination_var'
    Add { destination: String, left: String, right: String }, // left + right -> destination
    Print { source: String }, // Print value from 'source' register/temp
    Return { source: String }, // Return value from 'source' register/temp
    Label(String), // For jumps/branches
    Jump(String), // Unconditional jump
    JumpIfFalse { condition: String, label: String }, // Conditional jump
    // ... many more needed for a real language (Sub, Mul, Div, Call, etc.)
}

#[derive(Debug)]
pub struct IntermediateRepresentation {
    pub instructions: Vec<IrInstruction>,
    // May need symbol tables, function definitions, etc. here too
    temp_counter: usize, // For generating temporary variable names
}

impl IntermediateRepresentation {
    fn new() -> Self {
        IntermediateRepresentation {
            instructions: Vec::new(),
            temp_counter: 0,
        }
    }

    // Helper to generate unique temporary variable/register names
    fn new_temp(&mut self) -> String {
        let name = format!("_t{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }

     fn add_instruction(&mut self, instruction: IrInstruction) {
        self.instructions.push(instruction);
    }
}


// --- IR Generator ---

pub struct IrGenerator {
    // Potential state needed, e.g., mapping AST nodes to IR constructs, symbol info
    errors: Vec<String>, // To collect generation errors
}

impl IrGenerator {
    pub fn new() -> Self {
        IrGenerator {
            errors: Vec::new(),
        }
    }

    // Main entry point for IR generation
    pub fn generate(&mut self, program: &Program) -> Result<IntermediateRepresentation, Vec<String>> {
        println!("IR Generation Phase (Placeholder)");
        let mut ir = IntermediateRepresentation::new();

        for statement in &program.statements {
            if let Err(e) = self.generate_statement(statement, &mut ir) {
                self.errors.push(e);
            }
        }

        if self.errors.is_empty() {
            Ok(ir)
        } else {
            Err(self.errors.clone())
        }
    }

    // Placeholder functions for generating IR from different AST nodes
    fn generate_statement(&mut self, statement: &Statement, ir: &mut IntermediateRepresentation) -> Result<(), String> {
        match statement {
            Statement::LetStatement { name, value, .. } => {
                println!("Generating IR for LetStatement: {}", name.value);
                let value_reg = self.generate_expression(value, ir)?;
                ir.add_instruction(IrInstruction::Store {
                    source: value_reg,
                    destination_var: name.value.clone(), // Use the actual variable name
                });
            }
            Statement::ReturnStatement { return_value, .. } => {
                 println!("Generating IR for ReturnStatement");
                 let value_reg = self.generate_expression(return_value, ir)?;
                 ir.add_instruction(IrInstruction::Return { source: value_reg });
            }
            Statement::ExpressionStatement { expression, .. } => {
                 println!("Generating IR for ExpressionStatement");
                 // Generate IR for the expression, result might be unused
                 self.generate_expression(expression, ir)?;
            }
            // Add cases for other statement types
        }
        Ok(())
    }

    // Returns the temporary register/variable holding the result of the expression
    fn generate_expression(&mut self, expression: &Expression, ir: &mut IntermediateRepresentation) -> Result<String, String> {
         match expression {
            Expression::Identifier(ident) => {
                 println!("Generating IR for Identifier: {}", ident.value);
                 // TODO: Need symbol table lookup to know how to load the variable
                 // For now, assume it's directly usable (incorrect)
                 Ok(ident.value.clone())
            }
            Expression::IntLiteral { value, .. } => {
                 println!("Generating IR for IntLiteral: {}", value);
                 let temp_reg = ir.new_temp();
                 ir.add_instruction(IrInstruction::LoadInt {
                     destination: temp_reg.clone(),
                     value: *value,
                 });
                 Ok(temp_reg)
            }
            Expression::StringLiteral { value, .. } => {
                 println!("Generating IR for StringLiteral: {}", value);
                 let temp_reg = ir.new_temp();
                 ir.add_instruction(IrInstruction::LoadString {
                     destination: temp_reg.clone(),
                     value: value.clone(),
                 });
                 Ok(temp_reg)
            }
             Expression::Boolean { value, .. } => {
                 println!("Generating IR for Boolean: {}", value);
                 let temp_reg = ir.new_temp();
                 ir.add_instruction(IrInstruction::LoadBool {
                     destination: temp_reg.clone(),
                     value: *value,
                 });
                 Ok(temp_reg)
            }
            // Add cases for other expression types (Infix, Prefix, Call, etc.)
        }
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
    use crate::lexer::Lexer;
    use crate::parser::Parser;

     fn parse_helper(input: &str) -> Program {
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program();
        // For IR tests, we might need to allow parser errors if the focus is IR gen
        // assert!(parser.errors().is_empty(), "Parser errors found: {:?}", parser.errors());
        program
    }

    #[test]
    fn test_generate_let_ir() {
        // Note: Parser needs to handle expression parsing for this to work fully
        let input = "চলক x = ৫;";
        let program = parse_helper(input); // Parser currently uses placeholder expressions
        let mut generator = IrGenerator::new();
        let result = generator.generate(&program);

        assert!(result.is_ok(), "IR generation failed: {:?}", result.err());
        let ir = result.unwrap();

        // Expected IR (based on current placeholder parser/generator)
        let expected_ir = vec![
            // IR for the expression '৫' (placeholder in parser -> boolean false)
             IrInstruction::LoadBool { destination: "_t0".to_string(), value: false },
             // Store the result of the expression into 'x'
             IrInstruction::Store { source: "_t0".to_string(), destination_var: "x".to_string() },
        ];

        assert_eq!(ir.instructions, expected_ir, "Generated IR does not match expected IR");
        assert!(generator.errors.is_empty(), "IR generator reported errors: {:?}", generator.errors);
    }

     #[test]
    fn test_generate_return_ir() {
        let input = "ফেরত ১০;"; // Parser needs to handle expression parsing
        let program = parse_helper(input); // Parser currently uses placeholder expressions
        let mut generator = IrGenerator::new();
        let result = generator.generate(&program);

        assert!(result.is_ok(), "IR generation failed: {:?}", result.err());
        let ir = result.unwrap();

        // Expected IR (based on current placeholder parser/generator)
         let expected_ir = vec![
             // IR for the expression '১০' (placeholder in parser -> boolean false)
             IrInstruction::LoadBool { destination: "_t0".to_string(), value: false },
             // Return the result
             IrInstruction::Return { source: "_t0".to_string() },
         ];

        assert_eq!(ir.instructions, expected_ir, "Generated IR does not match expected IR");
        assert!(generator.errors.is_empty(), "IR generator reported errors: {:?}", generator.errors);
    }
}
