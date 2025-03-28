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


#[derive(Debug)]
pub enum ControlStructure {
    If {
        condition: String,
        body: Vec<String>,
        else_body: Option<Vec<String>>,
    },
    For {
        variable: String,
        values: Vec<String>,
        body: Vec<String>,
    },
}

pub struct ControlParser {
    current_structure: Option<ControlStructure>,
    // current_body: Vec<String>, // Removed unused field
    in_control_block: bool,
}

impl ControlParser {
    pub fn new() -> Self {
        Self {
            current_structure: None,
            // current_body: Vec::new(), // Removed unused field initialization
            in_control_block: false,
        }
    }

    // Parses a single line of the .bb script
    pub fn parse_line(&mut self, line: &str, command_map: &HashMap<String, String>) -> Option<String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return None; // Skip empty lines
        }

        let keyword = parts[0];
        let args = &parts[1..];

        // Handle lines within an active control block (if/for body)
        if self.in_control_block {
            match keyword {
                // --- End of If Block ---
                "শেষযদি" => {
                    if let Some(ControlStructure::If { condition, body, else_body }) = self.current_structure.take() {
                        let quoted_condition = VAR_REGEX.replace_all(&condition, |caps: &regex::Captures| {
                            format!("\"${{{}}}\"", mangle_identifier(&caps[1]))
                        });
                        let mut result = format!("if [ {} ]; then\n", quoted_condition);
                        // Add lines from the 'if' body
                        for body_line in body {
                            result.push_str(&format!("{}\n", self.transpile_command(&body_line, command_map))); // Removed indentation
                        }
                        // Add lines from the 'else' body if it exists
                        if let Some(else_lines) = else_body {
                            result.push_str("else\n");
                            for else_line in else_lines {
                                result.push_str(&format!("{}\n", self.transpile_command(&else_line, command_map))); // Removed indentation
                            }
                        }
                        result.push_str("fi\n");
                        self.in_control_block = false;
                        Some(result)
                    } else {
                        eprintln!("Error: 'শেষযদি' found without a matching 'যদি'.");
                        None // Or handle error appropriately
                    }
                }
                // --- Else Clause ---
                "নতুবা" => {
                    // Use body: _ to ignore the unused variable warning
                    if let Some(ControlStructure::If { body: _, else_body, .. }) = &mut self.current_structure {
                        if else_body.is_some() {
                             eprintln!("Error: Multiple 'নতুবা' clauses found for the same 'যদি'.");
                             // Decide how to handle: ignore, error out, etc.
                        } else {
                            // Just signal that we are now in the else block by initializing else_body
                            *else_body = Some(Vec::new());
                        }
                    } else {
                         eprintln!("Error: 'নতুবা' found without a matching 'যদি'.");
                    }
                    None // 'নতুবা' itself doesn't produce output, just changes state
                }
                 // --- End of For Block ---
                 "শেষপ্রতিটি" => {
                    if let Some(ControlStructure::For { variable, values, body }) = self.current_structure.take() {
                        let mangled_variable = mangle_identifier(&variable); // Mangle the variable name
                        let mut result = format!("for {} in {}; do\n", mangled_variable, values.join(" ")); // Use mangled name
                        // Add lines from the 'for' body
                        // TODO: Need to handle variable substitution ($variable) within the body if required.
                         // This might involve parsing the body_line further in transpile_command.
                         for body_line in body {
                             // Add debug prints to see the transpiled body line
                             let transpiled_body_line = self.transpile_command(&body_line, command_map);
                             eprintln!("[Debug] Original body line: '{}'", body_line); // Debug print
                             eprintln!("[Debug] Transpiled body line: '{}'", transpiled_body_line); // Debug print
                             result.push_str(&format!("{}\n", transpiled_body_line));
                         }
                         result.push_str("done\n");
                         self.in_control_block = false;
                        Some(result)
                    } else {
                        eprintln!("Error: 'শেষপ্রতিটি' found without a matching 'প্রতিটিরজন্য'.");
                        None // Or handle error appropriately
                    }
                }
                // --- Line inside a control block ---
                _ => {
                    // Add the raw line to the current body (if/for)
                    if let Some(structure) = &mut self.current_structure {
                        match structure {
                            ControlStructure::If { body, else_body, .. } => {
                                let trimmed_line_inner = line.trim(); // Trim the line first
                                if !trimmed_line_inner.is_empty() { // Avoid adding empty lines
                                    // If we are in the 'else' part, add to else_body, otherwise to body
                                    if else_body.is_some() {
                                        if let Some(else_lines) = else_body {
                                            else_lines.push(trimmed_line_inner.to_string());
                                        }
                                    } else {
                                        body.push(trimmed_line_inner.to_string());
                                    }
                                }
                            }
                            ControlStructure::For { body, .. } => {
                                let trimmed_line_inner = line.trim(); // Trim the line first
                                if !trimmed_line_inner.is_empty() { // Avoid adding empty lines
                                    body.push(trimmed_line_inner.to_string());
                                }
                            }
                        }
                    }
                    None // Lines inside blocks are processed when the block ends
                }
            }
        } else {
            // Handle lines outside any control block
            match keyword {
                // --- Start of If Block ---
                "যদি" => {
                    if args.is_empty() {
                         eprintln!("Error: 'যদি' requires a condition.");
                         return None;
                    }
                    let condition = args.join(" ");
                    self.current_structure = Some(ControlStructure::If {
                        condition,
                        body: Vec::new(),
                        else_body: None,
                    });
                    self.in_control_block = true;
                    None // Start of block doesn't produce output yet
                }
                // --- Start of For Block ---
                "প্রতিটিরজন্য" => {
                    // Expected syntax: প্রতিটিরজন্য <var> মধ্যে <val1> <val2> ...
                    if args.len() < 3 || args[1] != "মধ্যে" {
                        eprintln!("Error: Invalid 'প্রতিটিরজন্য' syntax. Expected: প্রতিটিরজন্য <variable> মধ্যে <values...>");
                        return None;
                    }
                    let variable = args[0].to_string();
                    // Convert numerals in values before storing
                    let values = args[2..].iter().map(|s| convert_bangla_numerals(s)).collect();
                    self.current_structure = Some(ControlStructure::For {
                        variable: variable.clone(), // Store original variable name if needed elsewhere
                        values,
                        body: Vec::new(),
                    });
                    self.in_control_block = true;
                    None // Start of block doesn't produce output yet
                }
                 // --- Regular Command ---
                 _ => {
                     // Transpile a standalone command and add a newline
                     Some(format!("{}\n", self.transpile_command(line, command_map)))
                 }
             }
         } // End of parse_line match block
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

} // Closing brace for impl ControlParser
