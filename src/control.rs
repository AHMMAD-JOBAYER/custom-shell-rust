use std::collections::HashMap;
// Import Regex - lazy_static is useful for compiling regex once
use regex::Regex;
use lazy_static::lazy_static;


// Pre-compile regexes
lazy_static! {
    // For finding variables to substitute: $identifier
    static ref VAR_REGEX: Regex = Regex::new(r"\$([_\p{XID_Start}][_\p{XID_Continue}]*)").unwrap();
    // For detecting assignment: identifier = value
    // Allows spaces around =. Captures identifier (1) and value (2).
    static ref ASSIGNMENT_REGEX: Regex = Regex::new(r"^\s*([_\p{XID_Start}][_\p{XID_Continue}]*)\s*=\s*(.*)$").unwrap();
}


// Function to mangle identifiers for safe use in Bash, allowing Unicode
fn mangle_identifier(name: &str) -> String {
    let mut mangled = String::new();
    let mut first_char = true;

    for c in name.chars() {
        if first_char {
            // First char must be a letter (XID_Start) or underscore
            // Bash requires first character to be ASCII letter or underscore
            if c.is_ascii_alphabetic() || c == '_' {
                mangled.push(c);
            } else {
                // Replace non-ASCII/non-underscore starters with hex code
                mangled.push_str(&format!("_u{:04X}", c as u32));
            }
        } else {
            // Subsequent chars must be ASCII alphanumeric or underscore
            if c.is_ascii_alphanumeric() || c == '_' {
                mangled.push(c);
            } else {
                // Replace non-compliant characters
                mangled.push_str(&format!("_u{:04X}", c as u32));
            }
        }
        first_char = false;
    }

    // If the original string was empty or started invalidly and resulted in empty mangled string
    if mangled.is_empty() && !name.is_empty() {
         mangled.push('_'); // Default to underscore if all chars were invalid
    }
    // Bash doesn't like identifiers starting with a digit, even if valid Unicode.
    // Prepend underscore if it starts with a digit.
    if let Some(first) = mangled.chars().next() {
        if first.is_ascii_digit() { // Only check ASCII digits for Bash compatibility start
            mangled.insert(0, '_');
        }
    }


    mangled
}

// Function to convert Bangla numerals to ASCII numerals
fn convert_bangla_numerals(input: &str) -> String {
    input.chars().map(|c| {
        match c {
            '০' => '0',
            '১' => '1',
            '২' => '2',
            '৩' => '3',
            '৪' => '4',
            '৫' => '5',
            '৬' => '6',
            '৭' => '7',
            '৮' => '8',
            '৯' => '9',
            _ => c, // Keep other characters as they are
        }
    }).collect()
}

// Enum to represent items within a control structure's body
#[derive(Debug, Clone)] // Added Clone
pub enum BodyItem { // Made public
    RawLine(String),
    TranspiledBlock(String),
}

#[derive(Debug, Clone)] // Added Clone
pub enum ControlStructure {
    If {
        condition: String,
        body: Vec<BodyItem>, // Changed to Vec<BodyItem>
        else_body: Option<Vec<BodyItem>>, // Changed to Option<Vec<BodyItem>>
    },
    For {
        variable: String,
        values: Vec<String>,
        body: Vec<BodyItem>, // Changed to Vec<BodyItem>
    },
}

pub struct ControlParser {
    block_stack: Vec<ControlStructure>, // Changed from Option<ControlStructure> to Vec
}

impl ControlParser {
    pub fn new() -> Self {
        Self {
            block_stack: Vec::new(), // Initialize the stack
        }
    }

    // Helper to generate Bash code from a Vec<BodyItem>
    fn generate_body_code(&self, body_items: &[BodyItem], command_map: &HashMap<String, String>) -> String {
        let mut code = String::new();
        for item in body_items {
            match item {
                BodyItem::RawLine(line) => {
                    // Transpile raw lines
                    code.push_str(&format!("{}\n", self.transpile_command(line, command_map)));
                }
                BodyItem::TranspiledBlock(block_code) => {
                    // Append already transpiled blocks directly
                    code.push_str(block_code); // Assume block_code already has necessary newlines
                }
            }
        }
        code
    }


    // Parses a single line of the .bb script
    pub fn parse_line(&mut self, line: &str, command_map: &HashMap<String, String>) -> Option<String> {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            return None; // Skip empty lines
        }

        let parts: Vec<&str> = trimmed_line.split_whitespace().collect();
        let keyword = parts[0];
        let args = &parts[1..];

        // --- Handle Keywords that Modify or End Blocks ---
        match keyword {
            // --- End of If Block ---
            "শেষযদি" => {
                if let Some(structure) = self.block_stack.last() {
                    if let ControlStructure::If { .. } = structure {
                        // Pop the If block
                        let popped_structure = self.block_stack.pop().unwrap(); // Safe due to check above
                        if let ControlStructure::If { condition, body, else_body } = popped_structure {
                            // Generate code for the popped If block
                            let processed_condition = self.process_condition(&condition); // Process condition
                            let mut block_code = format!("if [ {} ]; then\n", processed_condition);
                            block_code.push_str(&self.generate_body_code(&body, command_map));
                            if let Some(else_lines) = else_body {
                                block_code.push_str("else\n");
                                block_code.push_str(&self.generate_body_code(&else_lines, command_map));
                            }
                            block_code.push_str("fi\n");

                            // Check if it was nested
                            if let Some(parent_structure) = self.block_stack.last_mut() {
                                // Add the generated code as a TranspiledBlock to the parent
                                let item = BodyItem::TranspiledBlock(block_code);
                                match parent_structure {
                                    ControlStructure::If { body: parent_body, else_body: parent_else, .. } => {
                                        if parent_else.is_some() {
                                            parent_else.as_mut().unwrap().push(item);
                                        } else {
                                            parent_body.push(item);
                                        }
                                    }
                                    ControlStructure::For { body: parent_body, .. } => {
                                        parent_body.push(item);
                                    }
                                }
                                return None; // Added to parent, no output yet
                            } else {
                                // Not nested, return the generated code
                                return Some(block_code);
                            }
                        } else { unreachable!(); } // Should match the popped type
                    } else {
                        eprintln!("Error: 'শেষযদি' found, but the current block is not an 'If'.");
                        return None; // Error
                    }
                } else {
                    eprintln!("Error: 'শেষযদি' found outside of any block.");
                    return None; // Error
                }
            }
            // --- Else Clause ---
            "নতুবা" => {
                if let Some(structure) = self.block_stack.last_mut() {
                    if let ControlStructure::If { else_body, .. } = structure {
                        if else_body.is_some() {
                            eprintln!("Error: Multiple 'নতুবা' clauses found for the same 'যদি'.");
                        } else {
                            *else_body = Some(Vec::new()); // Mark that we are in the else part
                        }
                    } else {
                        eprintln!("Error: 'নতুবা' found, but the current block is not an 'If'.");
                    }
                } else {
                    eprintln!("Error: 'নতুবা' found outside of any block.");
                }
                return None; // 'নতুবা' itself doesn't produce output
            }
            // --- End of For Block ---
            "শেষপ্রতিটি" => {
                 if let Some(structure) = self.block_stack.last() {
                    if let ControlStructure::For { .. } = structure {
                        // Pop the For block
                        let popped_structure = self.block_stack.pop().unwrap(); // Safe due to check above
                        if let ControlStructure::For { variable, values, body } = popped_structure {
                            // Generate code for the popped For block
                            let mangled_variable = mangle_identifier(&variable);
                            let mut block_code = format!("for {} in {}; do\n", mangled_variable, values.join(" "));
                            block_code.push_str(&self.generate_body_code(&body, command_map));
                            block_code.push_str("done\n");

                            // Check if it was nested
                            if let Some(parent_structure) = self.block_stack.last_mut() {
                                // Add the generated code as a TranspiledBlock to the parent
                                let item = BodyItem::TranspiledBlock(block_code);
                                match parent_structure {
                                    ControlStructure::If { body: parent_body, else_body: parent_else, .. } => {
                                        if parent_else.is_some() {
                                            parent_else.as_mut().unwrap().push(item);
                                        } else {
                                            parent_body.push(item);
                                        }
                                    }
                                    ControlStructure::For { body: parent_body, .. } => {
                                        parent_body.push(item);
                                    }
                                }
                                return None; // Added to parent, no output yet
                            } else {
                                // Not nested, return the generated code
                                return Some(block_code);
                            }
                        } else { unreachable!(); } // Should match the popped type
                    } else {
                        eprintln!("Error: 'শেষপ্রতিটি' found, but the current block is not a 'For'.");
                        return None; // Error
                    }
                } else {
                    eprintln!("Error: 'শেষপ্রতিটি' found outside of any block.");
                    return None; // Error
                }
            }
            // --- Potentially Start of New Blocks or Regular Lines ---
            _ => {
                // Check if the stack is NOT empty - means this line is inside a block
                if let Some(current_block) = self.block_stack.last_mut() {
                    // Check if this line starts a *new* nested block
                    match keyword {
                        "যদি" => {
                            // Find the position of "তাহলে"
                            let then_pos = args.iter().position(|&s| s == "তাহলে");
                            let condition_parts = match then_pos {
                                Some(pos) => &args[..pos], // Take args before "তাহলে"
                                None => args, // Use all args if "তাহলে" is missing (though it should be there)
                            };
                            if condition_parts.is_empty() {
                                eprintln!("Error: Nested 'যদি' requires a condition before 'তাহলে'.");
                                return None;
                            }
                            let condition = condition_parts.join(" ");
                            let new_if = ControlStructure::If {
                                condition,
                                body: Vec::new(),
                                else_body: None,
                            };
                            self.block_stack.push(new_if);
                            return None; // Started nested block
                        }
                        "প্রতিটিরজন্য" => {
                            if args.len() < 3 || args[1] != "মধ্যে" {
                                eprintln!("Error: Invalid nested 'প্রতিটিরজন্য' syntax.");
                                return None;
                            }
                            let variable = args[0].to_string();
                            let values = args[2..].iter().map(|s| convert_bangla_numerals(s)).collect();
                            let new_for = ControlStructure::For {
                                variable,
                                values,
                                body: Vec::new(),
                            };
                            self.block_stack.push(new_for);
                            return None; // Started nested block
                        }
                        // --- Regular line inside a block ---
                        _ => {
                            let item = BodyItem::RawLine(trimmed_line.to_string());
                            match current_block {
                                ControlStructure::If { body, else_body, .. } => {
                                    if else_body.is_some() {
                                        else_body.as_mut().unwrap().push(item);
                                    } else {
                                        body.push(item);
                                    }
                                }
                                ControlStructure::For { body, .. } => {
                                    body.push(item);
                                }
                            }
                            return None; // Line added to current block's body
                        }
                    }
                } else {
                    // Stack is empty - handle top-level commands or start of blocks
                    match keyword {
                        "যদি" => {
                            // Find the position of "তাহলে"
                            let then_pos = args.iter().position(|&s| s == "তাহলে");
                            let condition_parts = match then_pos {
                                Some(pos) => &args[..pos], // Take args before "তাহলে"
                                None => args, // Use all args if "তাহলে" is missing (though it should be there)
                            };
                            if condition_parts.is_empty() {
                                eprintln!("Error: Top-level 'যদি' requires a condition before 'তাহলে'.");
                                return None;
                            }
                            let condition = condition_parts.join(" ");
                            let new_if = ControlStructure::If {
                                condition,
                                body: Vec::new(),
                                else_body: None,
                            };
                            self.block_stack.push(new_if);
                            return None; // Started top-level block
                        }
                        "প্রতিটিরজন্য" => {
                            if args.len() < 3 || args[1] != "মধ্যে" {
                                eprintln!("Error: Invalid top-level 'প্রতিটিরজন্য' syntax.");
                                return None;
                            }
                            let variable = args[0].to_string();
                            let values = args[2..].iter().map(|s| convert_bangla_numerals(s)).collect();
                            let new_for = ControlStructure::For {
                                variable,
                                values,
                                body: Vec::new(),
                            };
                            self.block_stack.push(new_for);
                            return None; // Started top-level block
                        }
                        // --- Regular top-level command ---
                        _ => {
                            // Transpile standalone command
                            return Some(format!("{}\n", self.transpile_command(trimmed_line, command_map)));
                        }
                    }
                }
            }
        } // End of outer match keyword
    } // End of parse_line function


    // Helper function to transpile a single command line
    // Handles assignments, command mapping, and variable substitution/mangling
    fn transpile_command(&self, line: &str, command_map: &HashMap<String, String>) -> String {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            return String::new();
        }

        // --- 1. Check for Assignment ---
        if let Some(caps) = ASSIGNMENT_REGEX.captures(trimmed_line) {
            let identifier = &caps[1];
            let value_part = &caps[2];

            let mangled_identifier = mangle_identifier(identifier);

            // Process the value part: substitute variables ($var) and convert numerals
            let processed_value = self.process_value(value_part);

            // Basic Bash assignment: wrap value in quotes for safety
            // More robust handling might be needed for complex values
            return format!("{}=\"{}\"", mangled_identifier, processed_value);
        }

        // --- 2. Handle Regular Commands (Not Assignment) ---
        // Find the first whitespace character to separate command from args
        if let Some(first_space_idx) = trimmed_line.find(char::is_whitespace) {
            let bb_command = &trimmed_line[..first_space_idx];
            let args_part = &trimmed_line[first_space_idx..].trim_start();

            // Transpile the command keyword using the map
            let bash_command = command_map.get(bb_command).map_or(bb_command, |s| s.as_str());

            // Process arguments: substitute variables ($var) and convert numerals
            let processed_args = self.process_value(args_part);

            format!("{} {}", bash_command, processed_args)

        } else {
            // Line has no spaces, treat the whole line as the keyword/command or a variable reference
            // Check if it's a known command
            if let Some(bash_command) = command_map.get(trimmed_line) {
                bash_command.to_string()
            }
            // Check if it's a variable reference ($var)
            else if let Some(caps) = VAR_REGEX.captures(trimmed_line) {
                 // Ensure the entire string was matched as a variable
                 if caps.get(0).unwrap().as_str() == trimmed_line {
                     let identifier = &caps[1];
                     format!("${}", mangle_identifier(identifier))
                 } else {
                     // Partial match or something else? Treat as literal.
                     trimmed_line.to_string()
                 }
            }
            // Otherwise, treat as a literal command/word (could be an error case depending on strictness)
            else {
                trimmed_line.to_string()
            }
        }
    }

    // Helper function to process a value/argument string:
    // - Substitutes $variables with their mangled form
    // - Converts Bangla numerals
    fn process_value(&self, value_part: &str) -> String {
         // First, substitute variables
         let substituted_vars = VAR_REGEX.replace_all(value_part, |caps: &regex::Captures| {
             let identifier = &caps[1];
             format!("${}", mangle_identifier(identifier)) // Prepend $ to the mangled identifier
         });

         // Then, convert numerals on the result
         convert_bangla_numerals(&substituted_vars)
    }

    // Helper function to process condition strings for Bash `test` command
    fn process_condition(&self, condition: &str) -> String {
        // Simple approach: Replace common operators. Assumes space separation.
        // A more robust parser would be needed for complex conditions.
        let parts: Vec<String> = condition.split_whitespace()
            .map(|part| {
                // Substitute variables first
                let var_substituted = VAR_REGEX.replace_all(part, |caps: &regex::Captures| {
                    format!("\"${{{}}}\"", mangle_identifier(&caps[1])) // Quote variables
                });
                // Convert numerals
                let numeral_converted = convert_bangla_numerals(&var_substituted);

                // Replace operators (ensure variables are quoted before this)
                match numeral_converted.as_str() {
                    "==" => "-eq".to_string(), // Assuming numeric comparison for ==
                    "!=" => "-ne".to_string(), // Assuming numeric comparison for !=
                    ">"  => "-gt".to_string(),
                    "<"  => "-lt".to_string(),
                    ">=" => "-ge".to_string(),
                    "<=" => "-le".to_string(),
                    // Add more operators or string comparisons if needed (e.g., using = for string eq)
                    _    => numeral_converted.to_string(), // Keep other parts (like numbers or quoted vars)
                }
            })
            .collect();

        parts.join(" ")
    }


} // Closing brace for impl ControlParser
