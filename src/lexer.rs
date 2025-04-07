// src/lexer.rs

use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone)] // Added Clone
pub enum TokenType {
    Illegal, // For unrecognized tokens
    EOF,

    // Identifiers + Literals
    Identifier,      // English identifiers
    BanglaIdentifier, // Bangla identifiers
    IntLiteral,      // Integer literals (could be English or Bangla digits)
    StringLiteral,   // String literals

    // Operators
    Assign,     // =
    Plus,       // +
    Minus,      // -
    Bang,       // !
    Asterisk,   // *
    Slash,      // /
    LessThan,   // <
    GreaterThan, // >
    Equal,      // ==
    NotEqual,   // !=

    // Delimiters
    Comma,      // ,
    Semicolon,  // ;
    LParen,     // (
    RParen,     // )
    LBrace,     // {
    RBrace,     // }

    // Keywords (Examples - needs expansion based on language design)
    Function,   // ফাংশন (Function) - Placeholder
    Let,        // চলক (Variable/Let) - Placeholder
    True,       // সত্য (True) - Placeholder
    False,      // মিথ্যা (False) - Placeholder
    If,         // যদি (If) - Placeholder
    Else,       // নাহলে (Else) - Placeholder
    Return,     // ফেরত (Return) - Placeholder
    Print,      // দেখাও (Show/Print) - Placeholder
}

fn get_keywords() -> HashMap<String, TokenType> {
    let mut keywords = HashMap::new();
    // --- Add Bangla Keywords Here ---
    // Example Keywords (replace/expand as needed)
    keywords.insert("ফাংশন".to_string(), TokenType::Function);
    keywords.insert("চলক".to_string(), TokenType::Let);
    keywords.insert("সত্য".to_string(), TokenType::True);
    keywords.insert("মিথ্যা".to_string(), TokenType::False);
    keywords.insert("যদি".to_string(), TokenType::If);
    keywords.insert("নাহলে".to_string(), TokenType::Else);
    keywords.insert("ফেরত".to_string(), TokenType::Return);
    keywords.insert("দেখাও".to_string(), TokenType::Print);
    // --- English Keywords (if any) ---
    // keywords.insert("let".to_string(), TokenType::Let);
    keywords
}

#[derive(Debug, PartialEq, Clone)] // Added Clone
pub struct Token {
    pub token_type: TokenType,
    pub literal: String, // Renamed from value for clarity
}

impl Token {
    pub fn new(token_type: TokenType, literal: String) -> Self { // Made public
        Token { token_type, literal }
    }
}

pub struct Lexer {
    input: String,
    position: usize,
    read_position: usize,
    ch: Option<char>,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut lexer = Lexer {
            input,
            position: 0,
            read_position: 0,
            ch: None,
        };
        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = None;
        } else {
            // Handle multi-byte characters correctly
            let current_char = self.input[self.read_position..].chars().next();
            self.ch = current_char;
            if let Some(c) = current_char {
                self.read_position += c.len_utf8();
            } else {
                 self.read_position += 1; // Should not happen if read_position < len
            }
        }
        self.position = self.read_position - self.ch.map_or(0, |c| c.len_utf8()); // Adjust position based on char length
    }

    fn peek_char(&self) -> Option<char> {
        if self.read_position >= self.input.len() {
            None
        } else {
            self.input.chars().nth(self.read_position)
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let tok = match self.ch {
            None => Token::new(TokenType::EOF, "".to_string()),
            Some('=') => {
                if self.peek_char() == Some('=') {
                    self.read_char(); // Consume the second '='
                    Token::new(TokenType::Equal, "==".to_string())
                } else {
                    Token::new(TokenType::Assign, "=".to_string())
                }
            }
            Some('!') => {
                 if self.peek_char() == Some('=') {
                    self.read_char(); // Consume the second '='
                    Token::new(TokenType::NotEqual, "!=".to_string())
                } else {
                    Token::new(TokenType::Bang, "!".to_string())
                }
            }
            Some('+') => Token::new(TokenType::Plus, "+".to_string()),
            Some('-') => Token::new(TokenType::Minus, "-".to_string()),
            Some('*') => Token::new(TokenType::Asterisk, "*".to_string()),
            Some('/') => Token::new(TokenType::Slash, "/".to_string()),
            Some('<') => Token::new(TokenType::LessThan, "<".to_string()),
            Some('>') => Token::new(TokenType::GreaterThan, ">".to_string()),
            Some(',') => Token::new(TokenType::Comma, ",".to_string()),
            Some(';') => Token::new(TokenType::Semicolon, ";".to_string()),
            Some('(') => Token::new(TokenType::LParen, "(".to_string()),
            Some(')') => Token::new(TokenType::RParen, ")".to_string()),
            Some('{') => Token::new(TokenType::LBrace, "{".to_string()),
            Some('}') => Token::new(TokenType::RBrace, "}".to_string()),
            Some('"') => self.read_string(), // Handle string literals
            Some(ch) => {
                if Self::is_bangla_char(ch) {
                    let literal = self.read_bangla_identifier();
                    let token_type = Self::lookup_ident(&literal); // Check if it's a keyword
                    return Token::new(token_type, literal); // Return directly
                } else if Self::is_letter(ch) {
                    let literal = self.read_identifier();
                    let token_type = Self::lookup_ident(&literal); // Check if it's a keyword (e.g., if English keywords are added)
                    return Token::new(token_type, literal); // Return directly
                } else if Self::is_digit(ch) || Self::is_bangla_digit(ch) {
                    let literal = self.read_number();
                    return Token::new(TokenType::IntLiteral, literal); // Return directly
                } else {
                    Token::new(TokenType::Illegal, ch.to_string()) // Unrecognized character
                }
            }
        };

        self.read_char(); // Consume the character for the current token
        tok
    }

    fn read_string(&mut self) -> Token {
        let start_position = self.position + 1; // Skip the opening quote
        loop {
            self.read_char();
            match self.ch {
                Some('"') | None => break, // End of string or EOF
                _ => {} // Continue consuming characters
            }
        }
        if self.ch == None {
             // Unterminated string
             Token::new(TokenType::Illegal, self.input[start_position..self.position].to_string())
        } else {
             Token::new(TokenType::StringLiteral, self.input[start_position..self.position].to_string())
        }
        // Note: The closing quote is consumed in the main next_token loop
    }

    fn read_bangla_identifier(&mut self) -> String {
        let start_position = self.position;
        while let Some(ch) = self.ch {
            // Include Bangla characters and potentially combining marks
            if !Self::is_bangla_char(ch) { // Adjust this condition if needed
                break;
            }
            self.read_char();
        }
        self.input[start_position..self.position].to_string()
    }

    // Helper to check if an identifier is a keyword
    fn lookup_ident(ident: &str) -> TokenType {
        let keywords = get_keywords();
        keywords.get(ident).cloned().unwrap_or(
            // Determine if it's English or Bangla based on first char (simplistic)
            if ident.chars().next().map_or(false, Self::is_bangla_char) {
                TokenType::BanglaIdentifier
            } else {
                TokenType::Identifier
            }
        )
    }


    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.ch {
            if !ch.is_whitespace() {
                break;
            }
            self.read_char();
        }
    }

    fn read_identifier(&mut self) -> String {
        let start_position = self.position;
        // Allow letters, digits (after first char), and underscore
        while let Some(ch) = self.ch {
            if !Self::is_letter(ch) && !Self::is_digit(ch) {
                break;
            }
            self.read_char();
        }
        self.input[start_position..self.position].to_string()
    }

    fn read_number(&mut self) -> String {
        let start_position = self.position;
        // Allow English and Bangla digits
        while let Some(ch) = self.ch {
             if !Self::is_digit(ch) && !Self::is_bangla_digit(ch) {
                break;
            }
            self.read_char();
        }
        self.input[start_position..self.position].to_string()
    }


    fn is_letter(ch: char) -> bool {
        ch.is_alphabetic() || ch == '_'
    }

    fn is_digit(ch: char) -> bool {
        ch.is_ascii_digit()
    }

     fn is_bangla_digit(ch: char) -> bool {
        // Range for Bangla digits ০ to ৯
        matches!(ch, '\u{09E6}'..='\u{09EF}')
    }

    fn is_bangla_char(ch: char) -> bool {
        // Basic check for Bangla Unicode range (letters, signs, etc.)
        // This might need refinement depending on what exactly constitutes an identifier
        ch >= '\u{0980}' && ch <= '\u{09FF}' // Removed unnecessary parentheses
    }
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bangla_keywords_and_identifiers() {
        let input = r#"
            চলক আমারচলক = ১০;
            যদি আমারচলক > ৫ {
                দেখাও "বড়";
            } নাহলে {
                দেখাও "ছোট";
            }
            ফাংশন যোগ(ক, খ) {
                ফেরত ক + খ;
            }
            সত্য_মিথ্যা = মিথ্যা;
        "#;
        let mut lexer = Lexer::new(input.to_string());

        let expected_tokens = vec![
            Token::new(TokenType::Let, "চলক".to_string()),
            Token::new(TokenType::BanglaIdentifier, "আমারচলক".to_string()),
            Token::new(TokenType::Assign, "=".to_string()),
            Token::new(TokenType::IntLiteral, "১০".to_string()), // Bangla digit
            Token::new(TokenType::Semicolon, ";".to_string()),
            Token::new(TokenType::If, "যদি".to_string()),
            Token::new(TokenType::BanglaIdentifier, "আমারচলক".to_string()),
            Token::new(TokenType::GreaterThan, ">".to_string()),
            Token::new(TokenType::IntLiteral, "৫".to_string()), // Bangla digit
            Token::new(TokenType::LBrace, "{".to_string()),
            Token::new(TokenType::Print, "দেখাও".to_string()),
            Token::new(TokenType::StringLiteral, "বড়".to_string()),
            Token::new(TokenType::Semicolon, ";".to_string()),
            Token::new(TokenType::RBrace, "}".to_string()),
            Token::new(TokenType::Else, "নাহলে".to_string()),
            Token::new(TokenType::LBrace, "{".to_string()),
            Token::new(TokenType::Print, "দেখাও".to_string()),
            Token::new(TokenType::StringLiteral, "ছোট".to_string()),
            Token::new(TokenType::Semicolon, ";".to_string()),
            Token::new(TokenType::RBrace, "}".to_string()),
            Token::new(TokenType::Function, "ফাংশন".to_string()),
            Token::new(TokenType::BanglaIdentifier, "যোগ".to_string()),
            Token::new(TokenType::LParen, "(".to_string()),
            Token::new(TokenType::BanglaIdentifier, "ক".to_string()),
            Token::new(TokenType::Comma, ",".to_string()),
            Token::new(TokenType::BanglaIdentifier, "খ".to_string()),
            Token::new(TokenType::RParen, ")".to_string()),
            Token::new(TokenType::LBrace, "{".to_string()),
            Token::new(TokenType::Return, "ফেরত".to_string()),
            Token::new(TokenType::BanglaIdentifier, "ক".to_string()),
            Token::new(TokenType::Plus, "+".to_string()),
            Token::new(TokenType::BanglaIdentifier, "খ".to_string()),
            Token::new(TokenType::Semicolon, ";".to_string()),
            Token::new(TokenType::RBrace, "}".to_string()),
            Token::new(TokenType::BanglaIdentifier, "সত্য_মিথ্যা".to_string()), // Mixed identifier
            Token::new(TokenType::Assign, "=".to_string()),
            Token::new(TokenType::False, "মিথ্যা".to_string()),
            Token::new(TokenType::Semicolon, ";".to_string()),
            Token::new(TokenType::EOF, "".to_string()),
        ];

        for expected in expected_tokens {
            let token = lexer.next_token();
            println!("Got: {:?}, Expected: {:?}", token, expected); // Debug print
            assert_eq!(token.token_type, expected.token_type);
            assert_eq!(token.literal, expected.literal);
        }
    }
}
