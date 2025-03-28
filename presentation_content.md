# Presentation: bbash - Bengali Script Transpiler

---

## Slide 1: Title Slide

*   **bbash: A Custom Script Transpiler and Executor**
*   Bridging Bengali Keywords with Bash Execution
*   *Stakeholder Update*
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
*   **Examples:**
    *   `দেখাও` -> `echo` (Show/Print)
    *   `লিস্ট` -> `ls` (List files)
    *   `ফোল্ডার_তৈরি` -> `mkdir` (Make directory)
    *   `ফাইল_তৈরি` -> `touch` (Create empty file)
    *   `মুছে_ফেল` -> `rm` (Remove file/directory)
    *   `কপি` -> `cp` (Copy)
    *   `সরান` -> `mv` (Move/Rename)
    *   *(... and others)*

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

*   **Language:** Rust (Chosen for performance, safety, and robust tooling)
*   **Key Libraries:**
    *   `clap`: For parsing command-line arguments.
    *   `serde_json`: For reading and parsing the `commands.json` map.
    *   Rust Standard Library (`std::fs`, `std::io`, `std::process`): For file operations, input/output, and running external processes.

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
    /home/algec/my_documnets/os_projects/custom_shell_rust
    README.md
    bbash
    target
    test.bb
    test_dir
    --- Script Finished (Exit Code: 0) ---
    ```

---

## Slide 10: Future Possibilities

*   Support for variables, loops, and conditional logic within `.bb` scripts.
*   Implementation of an interactive shell mode.
*   Expansion of the default Bengali command set.
*   Direct handling of piping (`|`) and redirection (`>`, `>>`) in `.bb` syntax.

---

## Slide 11: Thank You & Questions

*   Q&A

---
