# This is a test script for bbash
দেখাও "বাংলা ব্যাশ টেস্ট!"

ফোল্ডার_তৈরি test_dir
লিস্ট -l

ফাইল_তৈরি test_dir/my_file.txt
দেখাও_ফাইল test_dir/my_file.txt # Should be empty

দেখাও "কিছু লেখা যোগ করা হচ্ছে..." > test_dir/my_file.txt # Note: Redirection won't work yet!

কপি test_dir/my_file.txt test_dir/copied_file.txt
লিস্ট test_dir

# সরান test_dir/copied_file.txt test_dir/moved_file.txt # Uncomment later if needed

বর্তমান_ফোল্ডার

# মুছে_ফেল test_dir # Uncomment carefully!
