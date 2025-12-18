
//  ========================
//  Basic File Handling in Rust
//  ========================


use std::fs::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;


fn basic_file_handling() -> std::io::Result<()> {
    // Create a new file and write to it

    let path_loc = r"D:\my_text_file.txt";
    let path = Path::new(path_loc);
    // let mut file = File::create(path)?;
    // file.write(b"Let's put this in the file")?;
    // file.write("Let's put this in the file\n".as_bytes())?;

    // let mut file = OpenOptions::new()
    //     .append(true)
    //     .open(path)?;
    // file.write("\nAppending a new line.".as_bytes())?;


    // // writing a string  variable to a file

    // let str1 = "Hello, world!\nThis is a test file.\nHave a great day!";
    // file.write( str1.as_bytes())?;

    // // writing a vector into a string to a file

    // let some_vec = vec![1,2,3,4,5,6,7];

    // let str_from_vec = some_vec
    // .into_iter()
    // .map(|a| format!("{} \n", a.to_string()))
    // .collect::<String>();

    // file.write(str_from_vec.as_bytes())?;

    // // writing differnt data types into a file using format! macro

    // let (name, age ) = ("Jethro", 30);
    // let formated_str = format!("Iam {} and my Name is:{}", age, name);
    // file.write(formated_str.as_bytes())?;

    // Reading from a file 

    // let mut file = File::open(path)?;

    // let mut contents = String::new();
    // file.read_to_string(&mut contents)?;
    // println!("The file contains: {:?} ", contents);

    let mut file = File::open(path)?;
    let file_buffer = BufReader::new(file);
    for lines in file_buffer.lines() {
        println!("{:?}", lines?);
    }

    Ok(())
}

fn main() {
    basic_file_handling();
}
