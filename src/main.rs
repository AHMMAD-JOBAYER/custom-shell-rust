use std::env;
use std::fs;
use std::io::{self, Write}; // Re-add Write for outputting bash
use std::process::exit;

// Declare the modules for our compiler pipeline
mod lexer;
mod parser;
mod semantic_analyzer;
mod ir_generator;
mod codegen;

// Import necessary components
use lexer::Lexer;
use parser::Parser;
use semantic_analyzer::SemanticAnalyzer;
use ir_generator::IrGenerator;
use codegen::CodeGenerator;
use inkwell::context::Context;


fn main() -> io::Result<()> {
    println!("BanglaLang Compiler");

    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <source_file.bl>", args[0]); // Assuming .bl extension for BanglaLang
        exit(1);
    }

    let source_file_path = &args[1];
    println!("Compiling: {}", source_file_path);

    let source_code = fs::read_to_string(source_file_path)?;
    println!("Source code read successfully.");

    // --- Compiler Pipeline ---

    // 1. Lexing (implicitly done by Parser::new)
    println!("Initializing Lexer and Parser...");
    let lexer = Lexer::new(source_code); // Lexer takes ownership of source_code

    // 2. Parsing
    println!("Parsing...");
    let mut parser = Parser::new(lexer);
    let program = parser.parse_program();
    let parser_errors = parser.errors();
    if !parser_errors.is_empty() {
        eprintln!("Parser Errors:");
        for error in parser_errors {
            eprintln!("  - {}", error);
        }
        exit(1);
    }
    println!("Parsing successful.");

    // 3. Semantic Analysis
    println!("Analyzing semantics...");
    let mut analyzer = SemanticAnalyzer::new();
    if let Err(semantic_errors) = analyzer.analyze(&program) {
         eprintln!("Semantic Errors:");
        for error in semantic_errors {
            eprintln!("  - {:?}", error); // Use Debug print for SemanticError enum
        }
        exit(1);
    }
     println!("Semantic analysis successful.");


    // 4. IR Generation
    println!("Generating Intermediate Representation (IR)...");
    let mut ir_generator = IrGenerator::new();
     let ir = match ir_generator.generate(&program) {
         Ok(ir) => ir,
         Err(ir_errors) => {
             eprintln!("IR Generation Errors:");
             for error in ir_errors {
                 eprintln!("  - {}", error);
             }
             exit(1);
         }
     };
    println!("IR generation successful.");
    println!("Generated IR Instructions:\n{:?}", ir.instructions); // Print generated IR


    // 5. Code Generation (LLVM -> Bash)
    println!("Generating Bash code via LLVM...");
    let context = Context::create();
    let mut codegen = CodeGenerator::new(&context);
    let bash_code = match codegen.generate_bash(&ir) {
         Ok(code) => code,
         Err(codegen_errors) => {
             eprintln!("Code Generation Errors:");
             for error in codegen_errors {
                 eprintln!("  - {}", error);
             }
             exit(1);
         }
     };
    println!("Code generation successful.");


    // --- Output ---
    let output_file_path = source_file_path.replace(".bl", ".sh"); // Assuming .bl extension
    println!("Writing Bash script to: {}", output_file_path);

    let mut output_file = fs::File::create(&output_file_path)?;
    output_file.write_all(bash_code.as_bytes())?;

    // Make the script executable (Linux/macOS)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = output_file.metadata()?.permissions();
        perms.set_mode(0o755); // rwxr-xr-x
        fs::set_permissions(&output_file_path, perms)?;
        println!("Made script executable: {}", output_file_path);
    }


    println!("Compilation complete.");
    Ok(())

    /* --- Old Shell Code (Commented out/Removed) ---
    println!("Welcome to BanglaBash!");
    loop {
        print!("banglabash> ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let command = input.trim();
        if command.is_empty() { continue; }
        if command == "exit" || command == "প্রস্থান" {
            println!("Exiting BanglaBash.");
            break;
        }
        // ... rest of shell logic ...
    }
    */
}

/* --- Old Shell Helper Function (Commented out/Removed) ---
fn execute_command(command: &str, args: &[&str]) {
    // ... shell command execution logic ...
}
*/
