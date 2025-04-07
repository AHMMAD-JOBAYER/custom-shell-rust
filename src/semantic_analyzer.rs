// src/semantic_analyzer.rs
use crate::parser::{Program, Statement, Expression}; // Removed unused Identifier
// use std::collections::HashMap; // Removed unused HashMap (commented out for now)

// Possible semantic errors
#[derive(Debug, Clone, PartialEq)]
pub enum SemanticError {
    UndefinedVariable(String),
    TypeMismatch { expected: String, found: String },
    // Add more error types as needed
}

// Structure for the semantic analyzer
pub struct SemanticAnalyzer {
    // Potential state needed, e.g., symbol table
    // symbol_table: HashMap<String, SymbolInfo>,
    errors: Vec<SemanticError>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            // symbol_table: HashMap::new(),
            errors: Vec::new(),
        }
    }

    // Main entry point for analysis
    pub fn analyze(&mut self, program: &Program) -> Result<(), Vec<SemanticError>> {
        println!("Semantic Analysis Phase (Placeholder)");

        for statement in &program.statements {
            self.analyze_statement(statement);
        }

        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.clone()) // Return collected errors
        }
    }

    // Placeholder functions for analyzing different AST nodes
    fn analyze_statement(&mut self, statement: &Statement) {
        match statement {
            Statement::LetStatement { name, value, .. } => {
                // TODO: Analyze let statement
                // - Check if variable 'name' is already defined in the current scope
                // - Analyze the 'value' expression
                // - Add 'name' to the symbol table with its type
                println!("Analyzing LetStatement for: {}", name.value);
                self.analyze_expression(value);
            }
            Statement::ReturnStatement { return_value, .. } => {
                // TODO: Analyze return statement
                // - Analyze the 'return_value' expression
                // - Check if the return type matches the function's expected return type (if applicable)
                println!("Analyzing ReturnStatement");
                self.analyze_expression(return_value);
            }
            Statement::ExpressionStatement { expression, .. } => {
                // TODO: Analyze expression statement
                println!("Analyzing ExpressionStatement");
                self.analyze_expression(expression);
            }
            // Add cases for other statement types (If, Block, etc.)
        }
    }

    fn analyze_expression(&mut self, expression: &Expression) {
        match expression {
            Expression::Identifier(ident) => {
                // TODO: Check if identifier is defined in the symbol table
                println!("Analyzing Identifier: {}", ident.value);
            }
            Expression::IntLiteral { .. } => {
                // Usually nothing to check for literals themselves, but context might matter
                println!("Analyzing IntLiteral");
            }
            Expression::StringLiteral { .. } => {
                println!("Analyzing StringLiteral");
            }
             Expression::Boolean { .. } => {
                println!("Analyzing Boolean");
            }
            // Add cases for other expression types (Infix, Prefix, Call, etc.)
        }
        // TODO: Determine and return the type of the expression
    }

    // Helper to add an error
    fn add_error(&mut self, error: SemanticError) {
        self.errors.push(error);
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
        assert!(parser.errors().is_empty(), "Parser errors found: {:?}", parser.errors());
        program
    }

    #[test]
    fn test_analyze_simple_let() {
        let input = "চলক x = ৫;";
        let program = parse_helper(input);
        let mut analyzer = SemanticAnalyzer::new();
        let result = analyzer.analyze(&program);

        assert!(result.is_ok(), "Semantic analysis failed: {:?}", result.err());
        assert!(analyzer.errors.is_empty(), "Semantic analyzer reported errors: {:?}", analyzer.errors);
    }

     #[test]
    fn test_analyze_simple_return() {
        let input = "ফেরত ১০;";
        let program = parse_helper(input);
        let mut analyzer = SemanticAnalyzer::new();
        let result = analyzer.analyze(&program);

        assert!(result.is_ok(), "Semantic analysis failed: {:?}", result.err());
         assert!(analyzer.errors.is_empty(), "Semantic analyzer reported errors: {:?}", analyzer.errors);
    }

    // TODO: Add tests for actual semantic errors (e.g., undefined variable)
    // #[test]
    // fn test_undefined_variable() {
    //     let input = "x = ৫;"; // x is not defined with 'চলক'
    //     let program = parse_helper(input);
    //     let mut analyzer = SemanticAnalyzer::new();
    //     let result = analyzer.analyze(&program);
    //
    //     assert!(result.is_err(), "Semantic analysis should have failed for undefined variable");
    //     let errors = result.err().unwrap();
    //     assert_eq!(errors.len(), 1);
    //     assert!(matches!(errors[0], SemanticError::UndefinedVariable(ref name) if name == "x"));
    // }
}
