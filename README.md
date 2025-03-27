# Custom Rust Shell (bbash)

This project implements a custom shell named `bbash` using Rust.

## Setup

1.  **Install Rust:** If you don't have Rust installed, follow the instructions on the [official Rust website](https://www.rust-lang.org/tools/install).
2.  **Clone the repository:** If you haven't already, clone the project repository.
    ```bash
    git clone <repository-url> # Replace <repository-url> with the actual URL
    cd custom_shell_rust
    ```
3.  **Build the project:** Navigate to the `bbash` directory and build the project using Cargo, the Rust build tool and package manager.
    ```bash
    cd bbash
    cargo build
    ```
    This command compiles the source code and places the executable in the `target/debug/` directory within `bbash`.

## Working on the Project

The core logic of the shell resides in the `bbash/src` directory, primarily in `main.rs`. You can modify this file or add new Rust modules (`.rs` files) within `bbash/src` to extend functionality.

Configuration for custom commands might be found in `bbash/commands.json`.

## Testing Changes

To test your changes interactively, run the shell directly from the `bbash` directory using Cargo:

```bash
cd bbash # Ensure you are in the bbash directory
cargo run
```

This command compiles (if necessary) and executes the latest version of your code, allowing you to test the shell's behavior in real-time.

*Optional: If unit or integration tests are added later (typically in a `tests` directory or within the source files using `#[test]`), you can run them using:*
```bash
cargo test
```

## Contributing (Git & GitHub Workflow)

We use a standard GitHub workflow involving Pull Requests (PRs) to manage contributions. This ensures code quality and collaboration. If you are new to this process, follow these steps:

1.  **Create a New Branch:** Always work on a separate branch, not directly on `main`. Start from an up-to-date `main` branch.
    ```bash
    # Make sure you are on the main branch
    git checkout main

    # Pull the latest changes from the remote repository (usually 'origin')
    git pull origin main

    # Create a new branch for your feature or fix and switch to it
    git checkout -b your-descriptive-branch-name
    # (e.g., feature/add-history, fix/parsing-error)
    ```
2.  **Make Your Changes:** Edit the code in the `bbash/src` directory or other relevant files.
3.  **Stage and Commit:** Add your modified files to the staging area and commit them with a clear, concise message explaining the purpose of the changes.
    ```bash
    # Add specific files
    git add bbash/src/main.rs

    # Or add all changes in the current directory and subdirectories
    git add .

    # Commit the staged changes
    git commit -m "feat: Add basic command history feature"
    # (Try to follow conventional commit message formats if possible)
    ```
4.  **Push Your Branch:** Upload your local branch and its commits to the remote GitHub repository.
    ```bash
    git push origin your-descriptive-branch-name
    ```
5.  **Create a Pull Request (PR):**
    *   Go to the project's repository page on GitHub.
    *   You should see a notification suggesting you create a Pull Request from your recently pushed branch. Click the "Compare & pull request" button.
    *   Review your changes shown in the diff.
    *   Write a clear title and description for your PR, explaining what it does and why.
    *   Click "Create pull request".
6.  **Review and Merge:** Project maintainers will review your PR. They might provide feedback or request changes. Discuss any feedback and make necessary updates by committing and pushing to the *same branch*. Once the PR is approved, a maintainer will merge it into the `main` branch.

**Important:** Please **do not** push changes directly to the `main` branch. All changes should go through the Pull Request process.
