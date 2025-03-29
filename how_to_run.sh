#/bin/bash

# Instruction
# ./how_to_run.sh <file_name>

# Example
# ./how_to_run.sh test.bb

# only use files inside test_files folder only
# output will be stored in output.txt

cargo build
./target/debug/bbash ./test_files/$1 > output.txt