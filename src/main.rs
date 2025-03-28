use clap::Parser;
use serde_json;
use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod control;
use control::ControlParser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    input_file: PathBuf,

    #[arg(short, long, default_value = "commands.json")]
    map_file: PathBuf,

    #[arg(short = 't', long)]
    transpile_only: bool,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let map_path_to_load = if args.map_file.exists() {
        args.map_file.clone()
    } else {
        match env::current_exe() {
            Ok(exe_path) => {
                if let Some(exe_dir) = exe_path.parent() {
                    let default_map_name = Path::new("commands.json");
                    let path_near_exe = exe_dir.join(default_map_name);
                    if path_near_exe.exists() {
                        path_near_exe
                    } else {
                        args.map_file.clone()
                    }
                } else {
                    args.map_file.clone()
                }
            }
            Err(_) => args.map_file.clone(),
        }
    };

    let command_map: HashMap<String, String> = match load_command_map(&map_path_to_load) {
        Ok(map) => map,
        Err(e) => {
            eprintln!(
                "Error loading command map '{}': {}",
                map_path_to_load.display(),
                e
            );
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Failed to load command map",
            ));
        }
    };

    let bash_script_content = match transpile_script(&args.input_file, &command_map) {
        Ok(content) => content,
        Err(e) => {
            return Err(e);
        }
    };

    if bash_script_content.is_empty() {
        println!("Input script is empty or contains only comments. Nothing to execute.");
        println!("Input script is empty or contains only comments. Nothing to execute.");
        return Ok(());
    }

    let args = Args::parse();
    if args.transpile_only {
        print!("{}", bash_script_content);
    } else {
        execute_bash_script(&bash_script_content)?;
    }

    Ok(())
}

fn load_command_map(path: &PathBuf) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let file_content = fs::read_to_string(path)?;
    let map: HashMap<String, String> = serde_json::from_str(&file_content)?;
    Ok(map)
}

fn transpile_script(
    input_path: &PathBuf,
    command_map: &HashMap<String, String>,
) -> io::Result<String> {
    let file = File::open(input_path)?;
    let reader = io::BufReader::new(file);
    let mut bash_script = String::new();
    let errors_found = false;
    let mut control_parser = ControlParser::new();

    for (_line_num, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        let trimmed_line = line.trim();

        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue;
        }

        if let Some(bash_line) = control_parser.parse_line(trimmed_line, command_map) {
            bash_script.push_str(&bash_line);
        }
    }

    if errors_found {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Errors found during transpilation",
        ))
    } else {
        Ok(bash_script)
    }
}

fn execute_bash_script(script_content: &str) -> io::Result<()> {
    let temp_dir = env::current_dir().expect("current directory does not exist!");
    let temp_file_path = temp_dir.join(format!("bbash_temp_test.sh"));

    {
        let mut temp_file = File::create(&temp_file_path)?;
        temp_file.write_all(script_content.as_bytes())?;
    }

    println!("--- Executing Script ---");
    let mut child = Command::new("bash")
        .arg(&temp_file_path)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()?;

    let status = child.wait()?;
    println!(
        "--- Script Finished (Exit Code: {}) ---",
        status.code().unwrap_or(-1)
    );

    if !status.success() {
        Err(io::Error::new(
            io::ErrorKind::Other,
            "Script execution failed",
        ))
    } else {
        Ok(())
    }
}
