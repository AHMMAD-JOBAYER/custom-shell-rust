use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashMap;

lazy_static! {
    static ref VAR_REGEX: Regex = Regex::new(r"\$([_\p{XID_Start}][_\p{XID_Continue}]*)").unwrap();
    static ref ASSIGNMENT_REGEX: Regex =
        Regex::new(r"^\s*([_\p{XID_Start}][_\p{XID_Continue}]*)\s*=\s*(.*)$").unwrap();
}

fn mangle_identifier(name: &str) -> String {
    let mut mangled = String::new();
    let mut first_char = true;

    for c in name.chars() {
        if first_char {
            if c.is_ascii_alphabetic() || c == '_' {
                mangled.push(c);
            } else {
                mangled.push_str(&format!("_u{:04X}", c as u32));
            }
        } else {
            if c.is_ascii_alphanumeric() || c == '_' {
                mangled.push(c);
            } else {
                mangled.push_str(&format!("_u{:04X}", c as u32));
            }
        }
        first_char = false;
    }

    if mangled.is_empty() && !name.is_empty() {
        mangled.push('_');
    }
    if let Some(first) = mangled.chars().next() {
        if first.is_ascii_digit() {
            mangled.insert(0, '_');
        }
    }

    mangled
}

fn convert_bangla_numerals(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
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
            _ => c,
        })
        .collect()
}

#[derive(Debug, Clone)]
pub enum BodyItem {
    RawLine(String),
    TranspiledBlock(String),
}

#[derive(Debug, Clone)]
pub enum ControlStructure {
    If {
        condition: String,
        body: Vec<BodyItem>,
        else_body: Option<Vec<BodyItem>>,
    },
    For {
        variable: String,
        values: Vec<String>,
        body: Vec<BodyItem>,
    },
}

pub struct ControlParser {
    block_stack: Vec<ControlStructure>,
}

impl ControlParser {
    pub fn new() -> Self {
        Self {
            block_stack: Vec::new(),
        }
    }

    fn generate_body_code(
        &self,
        body_items: &[BodyItem],
        command_map: &HashMap<String, String>,
    ) -> String {
        let mut code = String::new();
        for item in body_items {
            match item {
                BodyItem::RawLine(line) => {
                    code.push_str(&format!("{}\n", self.transpile_command(line, command_map)));
                }
                BodyItem::TranspiledBlock(block_code) => {
                    code.push_str(block_code);
                }
            }
        }
        code
    }

    pub fn parse_line(
        &mut self,
        line: &str,
        command_map: &HashMap<String, String>,
    ) -> Option<String> {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            return None;
        }

        let parts: Vec<&str> = trimmed_line.split_whitespace().collect();
        let keyword = parts[0];
        let args = &parts[1..];

        match keyword {
            "শেষযদি" => {
                if let Some(structure) = self.block_stack.last() {
                    if let ControlStructure::If { .. } = structure {
                        let popped_structure = self.block_stack.pop().unwrap();
                        if let ControlStructure::If {
                            condition,
                            body,
                            else_body,
                        } = popped_structure
                        {
                            let processed_condition = self.process_condition(&condition);
                            let mut block_code = format!("if [ {} ]; then\n", processed_condition);
                            block_code.push_str(&self.generate_body_code(&body, command_map));
                            if let Some(else_lines) = else_body {
                                block_code.push_str("else\n");
                                block_code
                                    .push_str(&self.generate_body_code(&else_lines, command_map));
                            }
                            block_code.push_str("fi\n");

                            if let Some(parent_structure) = self.block_stack.last_mut() {
                                let item = BodyItem::TranspiledBlock(block_code);
                                match parent_structure {
                                    ControlStructure::If {
                                        body: parent_body,
                                        else_body: parent_else,
                                        ..
                                    } => {
                                        if parent_else.is_some() {
                                            parent_else.as_mut().unwrap().push(item);
                                        } else {
                                            parent_body.push(item);
                                        }
                                    }
                                    ControlStructure::For {
                                        body: parent_body, ..
                                    } => {
                                        parent_body.push(item);
                                    }
                                }
                                return None;
                            } else {
                                return Some(block_code);
                            }
                        } else {
                            unreachable!();
                        }
                    } else {
                        eprintln!("Error: 'শেষযদি' found, but the current block is not an 'If'.");
                        return None;
                    }
                } else {
                    eprintln!("Error: 'শেষযদি' found outside of any block.");
                    return None;
                }
            }
            "নতুবা" => {
                if let Some(structure) = self.block_stack.last_mut() {
                    if let ControlStructure::If { else_body, .. } = structure {
                        if else_body.is_some() {
                            eprintln!("Error: Multiple 'নতুবা' clauses found for the same 'যদি'.");
                        } else {
                            *else_body = Some(Vec::new());
                        }
                    } else {
                        eprintln!("Error: 'নতুবা' found, but the current block is not an 'If'.");
                    }
                } else {
                    eprintln!("Error: 'নতুবা' found outside of any block.");
                }
                return None;
            }
            "শেষপ্রতিটি" => {
                if let Some(structure) = self.block_stack.last() {
                    if let ControlStructure::For { .. } = structure {
                        let popped_structure = self.block_stack.pop().unwrap();
                        if let ControlStructure::For {
                            variable,
                            values,
                            body,
                        } = popped_structure
                        {
                            let mangled_variable = mangle_identifier(&variable);
                            let mut block_code =
                                format!("for {} in {}; do\n", mangled_variable, values.join(" "));
                            block_code.push_str(&self.generate_body_code(&body, command_map));
                            block_code.push_str("done\n");

                            if let Some(parent_structure) = self.block_stack.last_mut() {
                                let item = BodyItem::TranspiledBlock(block_code);
                                match parent_structure {
                                    ControlStructure::If {
                                        body: parent_body,
                                        else_body: parent_else,
                                        ..
                                    } => {
                                        if parent_else.is_some() {
                                            parent_else.as_mut().unwrap().push(item);
                                        } else {
                                            parent_body.push(item);
                                        }
                                    }
                                    ControlStructure::For {
                                        body: parent_body, ..
                                    } => {
                                        parent_body.push(item);
                                    }
                                }
                                return None;
                            } else {
                                return Some(block_code);
                            }
                        } else {
                            unreachable!();
                        }
                    } else {
                        eprintln!(
                            "Error: 'শেষপ্রতিটি' found, but the current block is not a 'For'."
                        );
                        return None;
                    }
                } else {
                    eprintln!("Error: 'শেষপ্রতিটি' found outside of any block.");
                    return None;
                }
            }
            _ => {
                if let Some(current_block) = self.block_stack.last_mut() {
                    match keyword {
                        "যদি" => {
                            let then_pos = args.iter().position(|&s| s == "তাহলে");
                            let condition_parts = match then_pos {
                                Some(pos) => &args[..pos],
                                None => args,
                            };
                            if condition_parts.is_empty() {
                                eprintln!(
                                    "Error: Nested 'যদি' requires a condition before 'তাহলে'."
                                );
                                return None;
                            }
                            let condition = condition_parts.join(" ");
                            let new_if = ControlStructure::If {
                                condition,
                                body: Vec::new(),
                                else_body: None,
                            };
                            self.block_stack.push(new_if);
                            return None;
                        }
                        "প্রতিটিরজন্য" => {
                            if args.len() < 3 || args[1] != "মধ্যে" {
                                eprintln!("Error: Invalid nested 'প্রতিটিরজন্য' syntax.");
                                return None;
                            }
                            let variable = args[0].to_string();
                            let values = args[2..]
                                .iter()
                                .map(|s| convert_bangla_numerals(s))
                                .collect();
                            let new_for = ControlStructure::For {
                                variable,
                                values,
                                body: Vec::new(),
                            };
                            self.block_stack.push(new_for);
                            return None;
                        }
                        _ => {
                            let item = BodyItem::RawLine(trimmed_line.to_string());
                            match current_block {
                                ControlStructure::If {
                                    body, else_body, ..
                                } => {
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
                            return None;
                        }
                    }
                } else {
                    match keyword {
                        "যদি" => {
                            let then_pos = args.iter().position(|&s| s == "তাহলে");
                            let condition_parts = match then_pos {
                                Some(pos) => &args[..pos],
                                None => args,
                            };
                            if condition_parts.is_empty() {
                                eprintln!(
                                    "Error: Top-level 'যদি' requires a condition before 'তাহলে'."
                                );
                                return None;
                            }
                            let condition = condition_parts.join(" ");
                            let new_if = ControlStructure::If {
                                condition,
                                body: Vec::new(),
                                else_body: None,
                            };
                            self.block_stack.push(new_if);
                            return None;
                        }
                        "প্রতিটিরজন্য" => {
                            if args.len() < 3 || args[1] != "মধ্যে" {
                                eprintln!("Error: Invalid top-level 'প্রতিটিরজন্য' syntax.");
                                return None;
                            }
                            let variable = args[0].to_string();
                            let values = args[2..]
                                .iter()
                                .map(|s| convert_bangla_numerals(s))
                                .collect();
                            let new_for = ControlStructure::For {
                                variable,
                                values,
                                body: Vec::new(),
                            };
                            self.block_stack.push(new_for);
                            return None;
                        }
                        _ => {
                            return Some(format!(
                                "{}\n",
                                self.transpile_command(trimmed_line, command_map)
                            ));
                        }
                    }
                }
            }
        }
    }

    fn transpile_command(&self, line: &str, command_map: &HashMap<String, String>) -> String {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            return String::new();
        }

        if let Some(caps) = ASSIGNMENT_REGEX.captures(trimmed_line) {
            let identifier = &caps[1];
            let value_part = &caps[2];

            let mangled_identifier = mangle_identifier(identifier);

            let processed_value = self.process_value(value_part);

            return format!("{}=\"{}\"", mangled_identifier, processed_value);
        }

        if let Some(first_space_idx) = trimmed_line.find(char::is_whitespace) {
            let bb_command = &trimmed_line[..first_space_idx];
            let args_part = &trimmed_line[first_space_idx..].trim_start();

            let bash_command = command_map
                .get(bb_command)
                .map_or(bb_command, |s| s.as_str());

            let processed_args = self.process_value(args_part);

            format!("{} {}", bash_command, processed_args)
        } else {
            if let Some(bash_command) = command_map.get(trimmed_line) {
                bash_command.to_string()
            } else if let Some(caps) = VAR_REGEX.captures(trimmed_line) {
                if caps.get(0).unwrap().as_str() == trimmed_line {
                    let identifier = &caps[1];
                    format!("${}", mangle_identifier(identifier))
                } else {
                    trimmed_line.to_string()
                }
            } else {
                trimmed_line.to_string()
            }
        }
    }

    fn process_value(&self, value_part: &str) -> String {
        let substituted_vars = VAR_REGEX.replace_all(value_part, |caps: &regex::Captures| {
            let identifier = &caps[1];
            format!("${}", mangle_identifier(identifier))
        });

        convert_bangla_numerals(&substituted_vars)
    }

    fn process_condition(&self, condition: &str) -> String {
        let parts: Vec<String> = condition
            .split_whitespace()
            .map(|part| {
                let var_substituted = VAR_REGEX.replace_all(part, |caps: &regex::Captures| {
                    format!("\"${{{}}}\"", mangle_identifier(&caps[1]))
                });
                let numeral_converted = convert_bangla_numerals(&var_substituted);

                match numeral_converted.as_str() {
                    "==" => "-eq".to_string(),
                    "!=" => "-ne".to_string(),
                    ">" => "-gt".to_string(),
                    "<" => "-lt".to_string(),
                    ">=" => "-ge".to_string(),
                    "<=" => "-le".to_string(),
                    _ => numeral_converted.to_string(),
                }
            })
            .collect();

        parts.join(" ")
    }
}
