# Test script for control structures

# Test if-else
দেখাও "Testing if-else structure..."
যদি [ -d "test_dir" ]
    দেখাও "test_dir exists!"
নাহলে
    দেখাও "test_dir does not exist, creating it..."
    ফোল্ডার_তৈরি test_dir
শেষ

# Test for loop
দেখাও "Testing for loop..."
জন্য i ভিতরে 1 2 3 4 5
    দেখাও "Loop iteration: $i"
শেষ_করো

# Test nested control structures
দেখাও "Testing nested structures..."
যদি [ -d "test_dir" ]
    দেখাও "test_dir exists, creating files..."
    জন্য i ভিতরে 1 2 3
        ফাইল_তৈরি "test_dir/file_$i.txt"
        দেখাও "Created file_$i.txt"
    শেষ_করো
নাহলে
    দেখাও "test_dir does not exist!"
শেষ

# List all files in test_dir
দেখাও "Contents of test_dir:"
লিস্ট test_dir 