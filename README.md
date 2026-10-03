# bbash — Bangla Shell Transpiler

**bbash** is a Rust-based transpiler that lets you write shell scripts in Bangla (Bengali) and executes them as standard Bash. It maps Bangla keywords to Bash commands and control structures, handles variable interpolation, and supports nested `if`/`else` and `for` loops.

---

## Features

| Category | Support |
|----------|---------|
| **Commands** | `দেখাও` → `echo`, `লিস্ট` → `ls`, `ফোল্ডার_তৈরি` → `mkdir`, `ফাইল_তৈরি` → `touch`, `মুছে_ফেল` → `rm`, `সরান` → `mv`, `কপি` → `cp`, `ফোল্ডার_খোলা` → `cd`, `বর্তমান_ফোল্ডার` → `pwd`, `দেখাও_ফাইল` → `cat`, `খোঁজ` → `grep` |
| **Control flow** | `যদি … তাহলে … নতুবা … শেষযদি` (if/then/else/fi), `প্রতিটিরজন্য var মধ্যে … শেষপ্রতিটি` (for loop) |
| **Variables** | Assignment (`সংখ্যা = ১০`), interpolation (`$সংখ্যা`), automatic Bangla→Latin numeral conversion (`১২৩` → `123`) |
| **Nesting** | Arbitrary nesting of `if`/`else` and `for` blocks |
| **Transpile-only mode** | Output the generated Bash without executing (`-t`/`--transpile-only`) |

---

## Quick Start

```bash
# 1. Build
cargo build --release

# 2. Run a script
./target/release/bbash tests/test_control.bb

# 3. Transpile only (prints Bash to stdout)
./target/release/bbash -t tests/test_control.bb
```

### Example script (`example.bb`)

```bangla
# variable assignment (Bangla numerals auto-converted)
সংখ্যা = ১০

# if / else with comparison operators
যদি $সংখ্যা > ৫ তাহলে
  দেখাও "সংখ্যা ৫ এর চেয়ে বড়"
  # nested for loop
  প্রতিটিরজন্য আইটেম মধ্যে ১ ২ ৩
    দেখাও "আইটেম: $আইটেম"
    যদি $আইটেম == ২ তাহলে
      দেখাও "আইটেমটি ২!"
    শেষযদি
  শেষপ্রতিটি
নতুবা
  দেখাও "সংখ্যা ৫ বা তার কম"
শেষযদি

দেখাও "সমাপ্ত"
```

Run it:

```bash
./target/release/bbash example.bb
```

Output:

```
সংখ্যা ৫ এর চেয়ে বড়
আইটেম: 1
আইটেম: ২
আইটেমটি ২!
আইটেম: ৩
সমাপ্ত
```

---

## Command Reference

| Bangla keyword | Bash equivalent |
|----------------|-----------------|
| `দেখাও` | `echo` |
| `লিস্ট` | `ls` |
| `ফোল্ডার_তৈরি` | `mkdir` |
| `ফাইল_তৈরি` | `touch` |
| `মুছে_ফেল` | `rm` |
| `সরান` | `mv` |
| `কপি` | `cp` |
| `ফোল্ডার_খোলা` | `cd` |
| `বর্তমান_ফোল্ডার` | `pwd` |
| `দেখাও_ফাইল` | `cat` |
| `খোঁজ` | `grep` |

### Control structures

```
যদি <condition> তাহলে
    <commands>
নতুবা
    <commands>
শেষযদি

প্রতিটিরজন্য <var> মধ্যে <values...>
    <commands>
শেষপ্রতিটি
```

Supported comparisons inside `যদি`: `==`, `!=`, `>`, `<`, `>=`, `<=` (mapped to Bash `-eq`, `-ne`, `-gt`, `-lt`, `-ge`, `-le`).

---

## Configuration

Command mappings live in **`commands.json`** (copied next to the binary at runtime). Edit it to add/rename commands.

```json
{
  "দেখাও": "echo",
  "লিস্ট": "ls",
  "...": "..."
}
```

---

## CLI Options

```
bbash [OPTIONS] <INPUT_FILE>

Arguments:
  <INPUT_FILE>     Path to the .bb script

Options:
  -m, --map-file <PATH>       Path to commands.json (default: commands.json next to binary)
  -t, --transpile-only        Print generated Bash to stdout instead of executing
  -h, --help                  Print help
  -V, --version               Print version
```

---

## Project Layout

```
bbash/
├── Cargo.toml
├── commands.json          # command mappings (copied to target/ at build)
├── src/
│   ├── main.rs            # CLI, transpile + execute pipeline
│   └── control.rs         # parser for if/for, variable handling, numeral conversion
├── tests/
│   ├── test.bb
│   ├── test_control.bb
│   ├── test_nested.bb
│   └── test_bangla_var.bb
└── target/
    └── release/bbash      # built binary
```

---

## Development

```bash
# Run tests
cargo test

# Run with a test script during development
cargo run -- tests/test_control.bb
```

### Adding a new command

1. Add the mapping to `commands.json`.
2. Rebuild (`cargo build`).
3. Use the Bangla keyword in your `.bb` scripts.

---

## Requirements

- **Rust** 1.70+ (2021 edition)
- **Bash** (for executing transpiled scripts)

Dependencies (see `Cargo.toml`):
- `clap` — CLI parsing
- `serde` / `serde_json` — command map loading
- `regex` / `lazy_static` — variable interpolation & numeral conversion
- `unicode-ident` — identifier validation
- `rand` — (unused currently, reserved)

---

## License

MIT — do whatever you want, just keep the notice.