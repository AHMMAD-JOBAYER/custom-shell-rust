use clap::Parser;
use serde_json;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::env; // For creating temp file path

// Define command-line arguments
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The input .bb script file to transpile and execute
    input_file: PathBuf,

    /// Optional path to the commands mapping JSON file
    #[arg(short, long, default_value = "commands.json")]
    map_file: PathBuf,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    // --- 1. Load Command Mapping ---
    let command_map: HashMap<String, String> = match load_command_map(&args.map_file) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("Error loading command map '{}': {}", args.map_file.display(), e);
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Failed to load command map"));
        }
    };

    // --- 2. Read Input File and Transpile ---
    let bash_script_content = match transpile_script(&args.input_file, &command_map) {
        Ok(content) => content,
        Err(e) => {
            // Transpile errors are already printed, just exit
            return Err(e);
        }
    };

    if bash_script_content.is_empty() {
        println!("Input script is empty or contains only comments. Nothing to execute.");
        return Ok(());
    }

    // --- 3. Create and Execute Temporary Bash Script ---
    execute_bash_script(&bash_script_content)?;

    Ok(())
}

// Function to load the JSON command map
fn load_command_map(path: &PathBuf) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let file_content = fs::read_to_string(path)?;
    let map: HashMap<String, String> = serde_json::from_str(&file_content)?;
    Ok(map)
}

// Function to transpile the .bb script to Bash
fn transpile_script(input_path: &PathBuf, command_map: &HashMap<String, String>) -> io::Result<String> {
    let file = File::open(input_path)?;
    let reader = io::BufReader::new(file);
    let mut bash_script = String::new();
    let mut errors_found = false;

    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        let trimmed_line = line.trim();

        // Skip empty lines and comments
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue;
        }

        // Split into keyword and arguments
        let mut parts = trimmed_line.splitn(2, char::is_whitespace);
        let bangla_keyword = match parts.next() {
            Some(kw) => kw,
            None => continue, // Should not happen with non-empty lines, but safe to skip
        };
        let args_part = parts.next().unwrap_or("").trim_start();

        // Translate keyword
        match command_map.get(bangla_keyword) {
            Some(bash_command) => {
                // Check for disallowed commands (currently none explicitly mapped, but good practice)
                // if bash_command == "cd" { // Example if we had a mapping for cd
                //     eprintln!("Error on line {}: The '{}' command ('{}') is not supported in scripts.", line_num + 1, bangla_keyword, bash_command);
                //     errors_found = true;
                //     continue;
                // }
                bash_script.push_str(bash_command);
                if !args_part.is_empty() {
                    bash_script.push(' ');
                    bash_script.push_str(args_part);
                }
                bash_script.push('\n');
            }
            None => {
                eprintln!("Error on line {}: Unknown command '{}'", line_num + 1, bangla_keyword);
                errors_found = true;
            }
        }
    }

    if errors_found {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "Errors found during transpilation"))
    } else {
        Ok(bash_script)
    }
}

// Function to execute the generated Bash script
fn execute_bash_script(script_content: &str) -> io::Result<()> {
    // Create a temporary file path
    let temp_dir = env::temp_dir();
    let temp_file_path = temp_dir.join(format!("bbash_temp_{}.sh", rand::random::<u32>()));

    // Write the script content to the temporary file
    { // Scope to ensure file is closed before execution
        let mut temp_file = File::create(&temp_file_path)?;
        temp_file.write_all(script_content.as_bytes())?;
    } // temp_file is closed here

    // Execute the script using bash
    println!("--- Executing Script ---");
    let mut child = Command::new("bash")
        .arg(&temp_file_path)
        .stdout(Stdio::inherit()) // Pipe stdout directly to parent
        .stderr(Stdio::inherit()) // Pipe stderr directly to parent
        .spawn()?;

    let status = child.wait()?;
    println!("--- Script Finished (Exit Code: {}) ---", status.code().unwrap_or(-1));

    // Clean up the temporary file
    fs::remove_file(&temp_file_path)?;

    if !status.success() {
        Err(io::Error::new(io::ErrorKind::Other, "Script execution failed"))
    } else {
        Ok(())
    }
}
