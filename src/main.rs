use clap::Parser;
use serde_json;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf}; // Import Path
use std::process::{Command, Stdio};
use std::env; // For executable path and temp file path

mod control;
use control::ControlParser;

// Define command-line arguments
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The input .bb script file to transpile and execute
    input_file: PathBuf,

    /// Optional path to the commands mapping JSON file
    #[arg(short, long, default_value = "commands.json")]
    map_file: PathBuf,

    /// Only transpile the script and print to stdout, do not execute
    #[arg(short = 't', long)]
    transpile_only: bool,
}

fn main() -> io::Result<()> {
    let args = Args::parse(); // Make args mutable

    // --- Determine the correct path for commands.json ---
    let map_path_to_load = if args.map_file.exists() {
        // If the provided path (default or user-specified) exists relative to CWD, use it.
        args.map_file.clone()
    } else {
        // Otherwise, try to find commands.json next to the executable.
        match env::current_exe() {
            Ok(exe_path) => {
                if let Some(exe_dir) = exe_path.parent() {
                    let default_map_name = Path::new("commands.json"); // Use the default name
                    let path_near_exe = exe_dir.join(default_map_name);
                    if path_near_exe.exists() {
                        // Found it near the executable, use this path.
                        path_near_exe
                    } else {
                        // Didn't find it near exe either, stick with the original path
                        // load_command_map will likely fail, but we report the original path.
                        args.map_file.clone()
                    }
                } else {
                    // Couldn't get executable directory, stick with original path.
                    args.map_file.clone()
                }
            }
            Err(_) => {
                // Couldn't get executable path, stick with original path.
                args.map_file.clone()
            }
        }
    };


    // --- 1. Load Command Mapping ---
    let command_map: HashMap<String, String> = match load_command_map(&map_path_to_load) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("Error loading command map '{}': {}", map_path_to_load.display(), e);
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
        println!("Input script is empty or contains only comments. Nothing to execute.");
        return Ok(());
    }

    // --- 3. Decide whether to execute or just print ---
    let args = Args::parse(); // Re-parse args here to access transpile_only
    if args.transpile_only {
        // Print the transpiled script directly to stdout
        print!("{}", bash_script_content); // Use print! to avoid extra newline
    } else {
        // Execute the script using the existing function
        execute_bash_script(&bash_script_content)?;
    }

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
    let errors_found = false; // Removed mut
    let mut control_parser = ControlParser::new();

    for (_line_num, line_result) in reader.lines().enumerate() { // Added underscore
        let line = line_result?;
        let trimmed_line = line.trim();

        // Skip empty lines and comments
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue;
        }

        // Parse line using control parser
        if let Some(bash_line) = control_parser.parse_line(trimmed_line, command_map) {
            // Append the result directly (parse_line now handles newlines)
            bash_script.push_str(&bash_line);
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
    let temp_dir = env::current_dir().expect("current directory does not exist!");
    let temp_file_path = temp_dir.join(format!("bbash_temp_test.sh"));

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
    // fs::remove_file(&temp_file_path)?;

    if !status.success() {
        Err(io::Error::new(io::ErrorKind::Other, "Script execution failed"))
    } else {
        Ok(())
    }
}
