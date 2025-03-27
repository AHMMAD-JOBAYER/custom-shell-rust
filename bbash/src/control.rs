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
    current_body: Vec<String>,
    in_control_block: bool,
}

impl ControlParser {
    pub fn new() -> Self {
        Self {
            current_structure: None,
            current_body: Vec::new(),
            in_control_block: false,
        }
    }

    pub fn parse_line(&mut self, line: &str, command_map: &HashMap<String, String>) -> Option<String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return None;
        }

        let keyword = parts[0];
        let args = &parts[1..];

        match keyword {
            "যদি" => {
                self.in_control_block = true;
                let condition = args.join(" ");
                self.current_structure = Some(ControlStructure::If {
                    condition,
                    body: Vec::new(),
                    else_body: None,
                });
                None
            }
            "নাহলে" => {
                if let Some(ControlStructure::If { body, .. }) = &mut self.current_structure {
                    let else_body = std::mem::replace(body, Vec::new());
                    if let Some(ControlStructure::If { else_body: else_block, .. }) = &mut self.current_structure {
                        *else_block = Some(else_body);
                    }
                }
                None
            }
            "শেষ" => {
                if let Some(structure) = self.current_structure.take() {
                    match structure {
                        ControlStructure::If { condition, body, else_body } => {
                            let mut result = format!("if {}; then\n", condition);
                            for line in body {
                                result.push_str(&format!("    {}\n", line));
                            }
                            if let Some(else_body) = else_body {
                                result.push_str("else\n");
                                for line in else_body {
                                    result.push_str(&format!("    {}\n", line));
                                }
                            }
                            result.push_str("fi\n");
                            self.in_control_block = false;
                            Some(result)
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }
            "জন্য" => {
                if args.len() >= 3 && args[1] == "ভিতরে" {
                    let variable = args[0].to_string();
                    let values = args[2..].join(" ").split_whitespace().map(String::from).collect();
                    self.current_structure = Some(ControlStructure::For {
                        variable,
                        values,
                        body: Vec::new(),
                    });
                    self.in_control_block = true;
                    None
                } else {
                    None
                }
            }
            "শেষ_করো" => {
                if let Some(ControlStructure::For { variable, values, body }) = self.current_structure.take() {
                    let mut result = format!("for {} in {}; do\n", variable, values.join(" "));
                    for line in body {
                        result.push_str(&format!("    {}\n", line));
                    }
                    result.push_str("done\n");
                    self.in_control_block = false;
                    Some(result)
                } else {
                    None
                }
            }
            _ => {
                if self.in_control_block {
                    if let Some(structure) = &mut self.current_structure {
                        match structure {
                            ControlStructure::If { body, .. } => {
                                body.push(line.to_string());
                            }
                            ControlStructure::For { body, .. } => {
                                body.push(line.to_string());
                            }
                        }
                    }
                    None
                } else {
                    command_map.get(keyword).map(|cmd| {
                        format!("{} {}\n", cmd, args.join(" "))
                    })
                }
            }
        }
    }
} 