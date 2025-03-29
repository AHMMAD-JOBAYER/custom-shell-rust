# Presentation: bbash - Bengali Script Transpiler

---

## Slide 1: Title Slide

*   **bbash: A Custom Script Transpiler and Executor**
*   Bridging Bengali Keywords with Bash Execution
*   *Course Project Update*
*   *[Date]*

---

## Slide 2: Project Goal

*   **Objective:** Enable users to write simple scripts using Bengali keywords.
*   **Mechanism:** Translate these scripts into standard Bash commands for execution.
*   **Benefit:** Increase accessibility to scripting via a natural language interface (Bengali).

---

## Slide 3: Core Feature: `.bb` Script Transpilation

*   `bbash` processes custom script files (e.g., `myscript.bb`).
*   Translates Bengali commands within the script into equivalent Bash commands.
*   **Example `.bb` Script:**
    ```bb
    # Simple script example
    দেখাও "Creating project directory..."
    ফোল্ডার_তৈরি my_project
    লিস্ট
    ```
*   **Transpiled Bash Output:**
    ```bash
    echo "Creating project directory..."
    mkdir my_project
    ls
    ```

---

## Slide 4: Feature: Bengali Command Keywords

*   Utilizes intuitive Bengali words mapped to common shell operations.
*   Defined in `commands.json`.
*   **Implemented Examples:**
    *   `দেখাও` -> `echo` (Show/Print)
    *   `লিস্ট` -> `ls` (List files)
    *   `ফোল্ডার_তৈরি` -> `mkdir` (Make directory)
    *   `ফাইল_তৈরি` -> `touch` (Create empty file)
    *   `মুছে_ফেল` -> `rm` (Remove file/directory)
    *   `সরান` -> `mv` (Move/Rename)
    *   `কপি` -> `cp` (Copy)
    *   `বর্তমান_ফোল্ডার` -> `pwd` (Present working directory)
    *   `দেখাও_ফাইল` -> `cat` (Show file content)
    *   `খোঁজ` -> `grep` (Search)

---

## Slide 5: Feature: Customizable Command Mapping

*   The keyword-to-command relationship is defined externally in `commands.json`.
    ```json
    {
      "দেখাও": "echo",
      "লিস্ট": "ls",
      "ফোল্ডার_তৈরি": "mkdir",
      // ... more commands
    }
    ```
*   **Advantage:** Allows easy modification or addition of new keywords without altering the core Rust application code. Provides flexibility.

---

## Slide 6: How It Works: Execution Flow

1.  **Invoke:** User runs `bbash <script_name.bb>`
2.  **Load Map:** `bbash` reads `commands.json`.
3.  **Transpile:** Reads `<script_name.bb>` line by line, translating Bengali keywords to Bash commands. Skips comments and empty lines.
4.  **Create Temp Script:** Writes the translated Bash code to a temporary file (e.g., `/tmp/bbash_temp_12345.sh`).
5.  **Execute:** Runs the temporary script using `/bin/bash`. Output is shown directly.
6.  **Report Status:** Displays the exit code of the script.
7.  **Cleanup:** Deletes the temporary script file.

---

## Slide 7: Feature: Error Handling

*   **Transpilation Errors:** Reports unknown Bengali keywords found in the `.bb` script, including the line number.
    ```
    Error on line 3: Unknown command 'ভুল_কম্যান্ড'
    ```
*   **Execution Errors:** Reports if the executed Bash script finishes with a non-zero exit code.
    ```
    --- Script Finished (Exit Code: 1) ---
    ```

---

## Slide 8: Technical Stack

*   **Language:** Rust
*   **Key Libraries:**
    *   `clap`: For parsing command-line arguments.
    *   `serde_json`: For reading and parsing the `commands.json` map.
    *   Rust Standard Library (`std::fs`, `std::io`, `std::process`, `std::env`): For file operations, input/output, process execution and environment access.

---

## Slide 9: Demo / Example Usage

*   *(This section would ideally show a live demo or screenshots)*
*   **1. Create `demo.bb`:**
    ```bb
    দেখাও "Hello from bbash!"
    বর্তমান_ফোল্ডার
    লিস্ট
    ```
*   **2. Run `bbash`:**
    ```bash
    # Assuming bbash executable is built and in PATH or run via cargo run --
    ./target/debug/bbash demo.bb
    ```
*   **3. Expected Output:**
    ```
    --- Executing Script ---
    Hello from bbash!
    README.md
    bbash
    target
    test.bb
    test_dir
    --- Script Finished (Exit Code: 0) ---
    ```

---

## Slide 10: Implemented Code Structure - Part 1: Argument Parsing & Command Map

*   **Struct `Args`**:
    *   Defined using `clap::Parser` for command-line argument parsing.
    *   Fields:
        *   `input_file`: `PathBuf` - Path to the input `.bb` script file.
        *   `map_file`: `PathBuf` - Path to the `commands.json` file (default: "commands.json").
    *   **Code:**
        ```rust
        #[derive(Parser, Debug)]
        #[command(author, version, about, long_about = None)]
        struct Args {
            /// The input .bb script file to transpile and execute
            input_file: PathBuf,

            /// Optional path to the commands mapping JSON file
            #[arg(short, long, default_value = "commands.json")]
            map_file: PathBuf,
        }
        ```
*   **Code in `src/main.rs`:**
    ```rust
        #[derive(Parser, Debug)]
        #[command(author, version, about, long_about = None)]
        struct Args {
            /// The input .bb script file to transpile and execute
            input_file: PathBuf,

            /// Optional path to the commands mapping JSON file
            #[arg(short, long, default_value = "commands.json")]
            map_file: PathBuf,
        }
    ```
*   **Function `load_command_map(path: &PathBuf)`**:
    *   Loads the command mapping from the specified JSON file.
    *   Uses `fs::read_to_string` to read file content.
    *   Uses `serde_json::from_str` to deserialize JSON into `HashMap<String, String>`.
    *   Returns `Result<HashMap<String, String>, Box<dyn std::error::Error>>`.
    *   **Code in `src/main.rs`:**
        ```rust
        fn load_command_map(path: &PathBuf) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
            let file_content = fs::read_to_string(path)?;
            let map: HashMap<String, String> = serde_json::from_str(&file_content)?;
            Ok(map)
        }
        ```
*   **(Part of) Function `main()`**:
    *   Parses command-line arguments using `Args::parse()`.
    *   Calls `load_command_map` to load the command map.
    *   Handles potential errors during command map loading.
    *   **Code:**
        ```rust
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
        ```

---

## Slide 11: Implemented Code Structure - Part 2: Script Transpilation

*   **Function `transpile_script(input_path: &PathBuf, command_map: &HashMap<String, String>)`**:
    *   Reads the input `.bb` script file line by line.
    *   Uses `io::BufReader` for efficient reading.
    *   Iterates through each line, skipping empty lines and comments.
    *   Splits each line into Bengali keyword and arguments.
    *   Translates Bengali keyword to Bash command using `command_map`.
    *   Appends the translated Bash command (and arguments) to `bash_script` string.
    *   Handles unknown commands and reports errors.
    *   Returns `Result<String, io::Error>` containing the transpiled Bash script or an error.
    *   **Code:**
        ```rust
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
        ```
*   **(Part of) Function `main()`**:
    *   Calls `transpile_script` to transpile the input script.
    *   Handles potential transpilation errors.
    *   **Code in `main()`:**
        ```rust
        fn main() -> io::Result<()> {
            // ... (previous code) ...

            // --- 2. Read Input File and Transpile ---
            let bash_script_content = match transpile_script(&args.input_file, &command_map) {
                Ok(content) => content,
                Err(e) => {
                    // Transpile errors are already printed, just exit
                    return Err(e);
                }
            };

            // ... (rest of main function) ...
        }
        ```

---

## Slide 12: Implemented Code Structure - Part 3: Script Execution

*   **Function `execute_bash_script(script_content: &str)`**:
    *   Creates a temporary Bash script file in the system's temp directory.
    *   Uses `env::temp_dir()` and `File::create` to create the temp file.
    *   Writes the `script_content` to the temp file.
    *   Executes the temporary script using `Command::new("bash")`.
    *   Pipes stdout and stderr to the parent process using `Stdio::inherit()`.
    *   Waits for the script to finish and gets the exit status.
    *   Prints script execution status and exit code.
    *   Deletes the temporary script file using `fs::remove_file`.
    *   Returns `Result<(), io::Error>` indicating success or failure of script execution.
*   **(Part of) Function `main()`**:
    *   Calls `execute_bash_script` to execute the transpiled script.
    *   Handles potential script execution errors.

---

## Slide 13: Future Possibilities

*   Support for variables, loops, and conditional logic within `.bb` scripts.
*   Implementation of an interactive shell mode.
*   Expansion of the default Bengali command set.
*   Direct handling of piping (`|`) and redirection (`>`, `>>`) in `.bb` syntax.

---

## Slide 14: Thank You & Questions

*   Q&A

---
