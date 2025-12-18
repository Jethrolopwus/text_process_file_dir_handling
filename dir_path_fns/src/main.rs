// ===========================
// DIRECTORY AND PATH RELATED FUNCTIONS
// ==============================


use std::path::{Path, PathBuf};
use std::env;
use std::fs;





fn main() {
    // -----------------------------
    // 1. Work with an example file path (pure path logic)
    // -----------------------------
    let logical_path = Path::new("D:/text_process_file_dir_handling/dir_path_fns/my_files.txt");

    println!(
        "Folder containing the file: {:?}",
        logical_path.parent().unwrap()
    );
    println!("Name of the file is: {:?}", logical_path.file_stem().unwrap());
    println!("Extension of the file is: {:?}", logical_path.extension().unwrap());

    // -----------------------------
    // 2. Build a real filesystem path using PathBuf
    // -----------------------------
    let mut file_path = PathBuf::from("D:/");
    file_path.push("Rust");
    file_path.push("dir_path_fns");
    file_path.push("my_files.txt");

    println!("Full file path is: {:?}", file_path);

    // -----------------------------
    // 3. Ensure directory exists
    // -----------------------------
    let dir_path = file_path.parent().unwrap();

    if !dir_path.exists() {
        fs::create_dir_all(dir_path)
            .expect("Failed to create directories");
    }

    // -----------------------------
    // 4. Ensure file exists
    // -----------------------------
    if !file_path.exists() {
        fs::write(&file_path, "Hello from Rust!\n")
            .expect("Failed to create file");
    }

    // -----------------------------
    // 5. Directory check (will be true)
    // -----------------------------
    let pics_dir = Path::new("D:/pics");

    if !pics_dir.exists() {
        fs::create_dir_all(pics_dir)
            .expect("Failed to create pics directory");
    }

    println!("Is the path Directory? {}", pics_dir.is_dir());

    // -----------------------------
    // 6. File check (will be true)
    // -----------------------------
    println!("Is the path File? {}", file_path.is_file());

    // -----------------------------
    // 7. Safe metadata access (no panic)
    // -----------------------------
    match file_path.metadata() {
        Ok(data) => {
            println!("File size is: {} bytes", data.len());
            println!("type of the file is: {:?}", data.file_type());
            println!("permissions of the file are: {:?}", data.permissions());

            if let Ok(modified) = data.modified() {
                println!("modified time is: {:?}", modified);
            }

            if let Ok(created) = data.created() {
                println!("created time is: {:?}", created);
            }
        }
        Err(e) => {
            eprintln!("Failed to read metadata: {}", e);
        }
    }


    let path = Path::new(r"D:/");
    for files in path.read_dir().expect("read_dir call failed") {
        println!("{:?} ", files.unwrap().path());
    }

    let  cur_path = env::current_dir().expect("cannot access curent directory");
    println!("{:?}", cur_path);
    // Create a new Directory

    println!("Create a new Directory: {:?}", fs::create_dir("D:/new_dir"));

    println!("create a new directory and sub-directories: {:?}", fs::create_dir_all("D:/new_dir/sub_dir1/sub_dir2"));
    // Remove the created Directory and sub-directories
    println!("Remove the created sub-directories: {:?}", fs::remove_dir_all("D:/new_dir"));
    println!("Remove the created Directory: {:?}", fs::remove_dir("D:/new_dir"));

    //  remove a file
    println!("remove a file: {:?}", fs::remove_file("D:/text_process_file_dir_handling/dir_path_fns/my_files.txt"));

    // rename a file
    println!("rename a file: {:?}", fs::rename("D:/text_process_file_dir_handling/dir_path_fns/my_files_renamed.txt", "D:/text_process_file_dir_handling/dir_path_fns/my_files.txt"));

    // copy a file
    println!("copy content from one file to another: {:?}", fs::copy("D:/text_process_file_dir_handling/dir_path_fns/my_files.txt", "D:/text_process_file_dir_handling/dir_path_fns/my_files_copy.txt"));
 }