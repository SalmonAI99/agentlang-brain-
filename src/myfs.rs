use std::env;
use std::fs;

pub fn cat() -> String {

    let file_path = "./src/text/poem.txt";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
    contents
}
