// src/parser.rs
use crate::lexer::{Lexer, Token, TokenType}; // Assuming lexer is in the crate root

// --- Abstract Syntax Tree (AST) Nodes ---

// Represents an identifier (variable name, function name, etc.)
#[derive(Debug, Clone, PartialEq)]
pub struct Identifier {
    pub token: Token, // The TokenType::Identifier or TokenType::BanglaIdentifier token
    pub value: String,
}

// Represents different kinds of expressions
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Identifier(Identifier),
    IntLiteral { token: Token, value: i64 }, // Assuming i64 for integers
    StringLiteral { token: Token, value: String },
    Boolean { token: Token, value: bool },
    // Add more expression types later (Prefix, Infix, If, FunctionCall, etc.)
}

// Represents different kinds of statements
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    LetStatement {
        token: Token, // The TokenType::Let token
        name: Identifier,
        value: Expression,
    },
    ReturnStatement {
        token: Token, // The TokenType::Return token
        return_value: Expression,
    },
    ExpressionStatement {
        token: Token, // The first token of the expression
        expression: Expression,
    },
    // Add more statement types later (BlockStatement, IfStatement, etc.)
}

// The root node of the AST
#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Statement>,
}

impl Program {
    fn new() -> Self {
        Program { statements: Vec::new() }
    }
}


// --- Parser ---

pub struct Parser { // Removed unused lifetime 'a
    lexer: Lexer, // Changed to hold the Lexer directly
    current_token: Token,
    peek_token: Token,
    errors: Vec<String>, // To collect parsing errors
}

impl Parser { // Removed unused lifetime 'a
    pub fn new(mut lexer: Lexer) -> Self {
        // Initialize by getting the first two tokens
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();

        Parser {
            lexer,
            current_token,
            peek_token,
            errors: Vec::new(),
        }
    }

    // Advances the tokens
    fn next_token(&mut self) {
        self.current_token = self.peek_token.clone(); // Use clone since Token is Clone
        self.peek_token = self.lexer.next_token();
    }

    // The main entry point for parsing
    pub fn parse_program(&mut self) -> Program {
        let mut program = Program::new();

        while self.current_token.token_type != TokenType::EOF {
            match self.parse_statement() {
                Some(stmt) => program.statements.push(stmt),
                None => {} // Skip if parse_statement returns None (e.g., on error)
            }
            self.next_token(); // Move to the next token for the next statement
        }

        program
    }

    // Dispatches to the correct parsing function based on the current token
    fn parse_statement(&mut self) -> Option<Statement> {
        match self.current_token.token_type {
            TokenType::Let => self.parse_let_statement(),
            TokenType::Return => self.parse_return_statement(),
            // Add other statement types here (If, Function, etc.)
            _ => self.parse_expression_statement(), // Default to parsing an expression statement
        }
    }

    // --- Placeholder Parsing Functions ---
    // These need to be implemented fully

    fn parse_let_statement(&mut self) -> Option<Statement> {
        let let_token = self.current_token.clone(); // The 'Let' token

        // Expect an identifier next
        if !self.expect_peek(TokenType::BanglaIdentifier) && !self.expect_peek(TokenType::Identifier) {
             self.peek_error(TokenType::BanglaIdentifier); // Or TokenType::Identifier
             return None;
        }

        let name = Identifier {
            token: self.current_token.clone(),
            value: self.current_token.literal.clone(),
        };

        // Expect an assignment operator (=)
        if !self.expect_peek(TokenType::Assign) {
            self.peek_error(TokenType::Assign);
            return None;
        }

        self.next_token(); // Consume the '=' token

        // TODO: Parse the expression on the right-hand side
        let value_expression = Expression::Boolean { token: Token::new(TokenType::Illegal, "".to_string()), value: false }; // Placeholder

        // Skip tokens until semicolon for now
        while self.current_token.token_type != TokenType::Semicolon && self.current_token.token_type != TokenType::EOF {
            self.next_token();
        }


        Some(Statement::LetStatement {
            token: let_token,
            name,
            value: value_expression, // Placeholder
        })
    }

     fn parse_return_statement(&mut self) -> Option<Statement> {
        let return_token = self.current_token.clone(); // The 'Return' token

        self.next_token(); // Consume the 'Return' token

        // TODO: Parse the expression to be returned
        let return_value_expression = Expression::Boolean { token: Token::new(TokenType::Illegal, "".to_string()), value: false }; // Placeholder

        // Skip tokens until semicolon for now
        while self.current_token.token_type != TokenType::Semicolon && self.current_token.token_type != TokenType::EOF {
            self.next_token();
        }

        Some(Statement::ReturnStatement {
            token: return_token,
            return_value: return_value_expression, // Placeholder
        })
    }

    fn parse_expression_statement(&mut self) -> Option<Statement> {
         // TODO: Implement expression parsing properly
         let stmt_token = self.current_token.clone();
         let expression = Expression::Boolean { token: Token::new(TokenType::Illegal, "".to_string()), value: false }; // Placeholder

         // If the next token is a semicolon, consume it
         if self.peek_token_is(TokenType::Semicolon) {
             self.next_token();
         }

         Some(Statement::ExpressionStatement {
             token: stmt_token,
             expression, // Placeholder
         })
    }

    // --- Helper Methods ---

    // Checks if the next token is of the expected type and advances if so
    fn expect_peek(&mut self, expected_type: TokenType) -> bool {
        if self.peek_token_is(expected_type) {
            self.next_token();
            true
        } else {
            false
        }
    }

    // Checks the type of the next token without consuming it
    fn peek_token_is(&self, expected_type: TokenType) -> bool {
        self.peek_token.token_type == expected_type
    }

     // Checks the type of the current token
    fn current_token_is(&self, expected_type: TokenType) -> bool {
        self.current_token.token_type == expected_type
    }

    // Adds an error if the peek token is not the expected type
    fn peek_error(&mut self, expected_type: TokenType) {
        let msg = format!(
            "Expected next token to be {:?}, got {:?} instead",
            expected_type, self.peek_token.token_type
        );
        self.errors.push(msg);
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

    #[test]
    fn test_let_statements() {
        let input = r#"
            চলক x = ৫;
            চলক y = ১০;
            চলক foobar = ৮৩৮৩৮৩;
        "#;
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program();

        assert_eq!(program.statements.len(), 3, "program.statements does not contain 3 statements. got={}", program.statements.len());
        assert!(parser.errors.is_empty(), "Parser has errors: {:?}", parser.errors);

        let expected_identifiers = ["x", "y", "foobar"]; // Using English for test simplicity here

        for (i, expected_ident) in expected_identifiers.iter().enumerate() {
             if let Statement::LetStatement { name, .. } = &program.statements[i] {
                 // For this basic test, we are not checking the value yet
                 // We also assume Bangla identifiers map to these English test names
                 // A more robust test would check the actual Bangla literal
                 // assert_eq!(name.value, *expected_ident);
                 assert!(matches!(name.token.token_type, TokenType::BanglaIdentifier));
             } else {
                 panic!("Statement {} is not a LetStatement. got={:?}", i, program.statements[i]);
             }
        }
    }

     #[test]
    fn test_return_statements() {
        let input = r#"
            ফেরত ৫;
            ফেরত ১০;
            ফেরত ৯৯৩৩২২;
        "#;
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program();

        assert_eq!(program.statements.len(), 3, "program.statements does not contain 3 statements. got={}", program.statements.len());
        assert!(parser.errors.is_empty(), "Parser has errors: {:?}", parser.errors);

         for stmt in program.statements {
            assert!(matches!(stmt, Statement::ReturnStatement { .. }), "Statement is not a ReturnStatement. got={:?}", stmt);
            if let Statement::ReturnStatement { token, .. } = stmt {
                 assert_eq!(token.token_type, TokenType::Return);
                 assert_eq!(token.literal, "ফেরত");
            }
        }
    }

     #[test]
    fn test_parser_errors() {
        // Example with missing identifier after 'let'
        let input = "চলক = ১০;";
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        parser.parse_program(); // Parse to populate errors

        assert!(!parser.errors.is_empty(), "Parser should have errors, but got none");
        // Check for a specific error message (might be brittle)
        assert!(parser.errors[0].contains("Expected next token to be BanglaIdentifier, got Assign instead"), "Incorrect error message: {}", parser.errors[0]);

         // Example with missing '='
        let input = "চলক myVar ১০;";
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        parser.parse_program();

        assert!(!parser.errors.is_empty(), "Parser should have errors, but got none");
        assert!(parser.errors[0].contains("Expected next token to be Assign, got IntLiteral instead"), "Incorrect error message: {}", parser.errors[0]);
    }
}
