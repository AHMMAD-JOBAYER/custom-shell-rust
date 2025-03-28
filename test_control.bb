# Test script for control structures

# Test if-else
দেখাও "Testing if-else structure..."
যদি [ -d "test_dir" ]
    দেখাও "test_dir exists!"
নতুবা
    দেখাও "test_dir does not exist, creating it..."
    ফোল্ডার_তৈরি test_dir
শেষযদি

# Test for loop
দেখাও "Testing for loop..."
প্রতিটিরজন্য i মধ্যে 1 2 3 4 5
    দেখাও "Loop iteration: $i"
শেষপ্রতিটি

# Test nested control structures
দেখাও "Testing nested structures..."
যদি [ -d "test_dir" ]
    দেখাও "test_dir exists, creating files..."
    প্রতিটিরজন্য i মধ্যে 1 2 3
        ফাইল_তৈরি "test_dir/file_$i.txt"
        দেখাও "Created file_$i.txt"
    শেষপ্রতিটি
নতুবা
    দেখাও "test_dir does not exist!"
শেষযদি

# List all files in test_dir
দেখাও "Contents of test_dir:"
লিস্ট test_dir
