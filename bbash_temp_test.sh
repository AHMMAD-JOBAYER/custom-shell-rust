echo "বাংলা ব্যাশ টেস্ট!"
mkdir test_dir
ls -l
touch test_dir/my_file.txt
cat test_dir/my_file.txt # Should be empty
echo "কিছু লেখা যোগ করা হচ্ছে..." > test_dir/my_file.txt # Note: Redirection won't work yet!
cp test_dir/my_file.txt test_dir/copied_file.txt
ls test_dir
pwd
