use std::collections::HashMap;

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
                        let mut result = format!("if {}; then\n", condition);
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
                        let mut result = format!("for {} in {}; do\n", variable, values.join(" "));
                        // Add lines from the 'for' body
                        for body_line in body {
                            result.push_str(&format!("{}\n", self.transpile_command(&body_line, command_map))); // Removed indentation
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
                    let values = args[2..].iter().map(|s| s.to_string()).collect();
                    self.current_structure = Some(ControlStructure::For {
                        variable,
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

    // Helper function to transpile a single command line (handles mapping)
    // This version attempts to preserve arguments with spaces/quotes better.
    fn transpile_command(&self, line: &str, command_map: &HashMap<String, String>) -> String {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            return String::new();
        }

        // Find the first whitespace character to separate command from args
        if let Some(first_space_idx) = trimmed_line.find(char::is_whitespace) {
            let keyword = &trimmed_line[..first_space_idx];
            let rest_of_line = &trimmed_line[first_space_idx..].trim_start(); // Get args part

            // Check if the keyword exists in the map
            if let Some(bash_command) = command_map.get(keyword) {
                // Replace only the keyword, keep the rest of the line as is
                format!("{} {}", bash_command, rest_of_line)
            } else {
                // Keyword not in map, return the original trimmed line
                trimmed_line.to_string()
            }
        } else {
            // Line has no spaces, treat the whole line as the keyword
            if let Some(bash_command) = command_map.get(trimmed_line) {
                bash_command.to_string() // Map the whole line if it's a single word command
            } else {
                // Not in map, return the original trimmed line
                trimmed_line.to_string()
            }
        }
    }
} // Closing brace for impl ControlParser
