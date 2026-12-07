use std::{fs, process::exit};

pub fn read_text_file(file_path: &str) -> String {
    match fs::read_to_string(file_path) {
        Ok(v) => return v,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            exit(-1);
        }
    };
}