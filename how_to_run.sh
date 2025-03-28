# this will run test_bangla_var.bb file
cd bbash
cargo build
./target/debug/bbash ../$1 > ../output.txt