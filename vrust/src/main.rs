use base64::{Engine as _, engine::general_purpose::STANDARD};

use std::env;
use std::fs;

fn main() {
    let key: u8 = 0xE7;
    let mut file_path = "";
    let args: Vec<String> = env::args().collect();

    if args.len() > 0 {
        file_path = &args[1];
    }
    let file_content = fs::read_to_string(file_path).expect("Failed to read the file.");

    for arg in &args[2..] {
        match arg.as_str() {
            "--help" => {
                println!("program usage: whatfile [file_path] [args]");
                println!("\t[file_path]: path to your file like in './' or in '/tmp/example'.");
                println!("\t[args]:");
                println!("\t\t--help: Prints this help menu.");
                println!("\t\t-H: Obfuscates the file content.");
                println!(
                    "\t\t-R: Reverse the operation, returns file content to their original state."
                );
            }
            "-H" => {
                let hidden: Vec<u8> = file_content.bytes().map(|b| b ^ key).collect();
                let obf_text = STANDARD.encode(&hidden);
                fs::write(file_path, obf_text).expect("Cannot write a new file");
            }
            "-R" => {
                let encoded_content = fs::read(file_path).expect("Failed to read the file.");
                let base64_text = STANDARD
                    .decode(&encoded_content)
                    .expect("Valid bas64 text.");
                let decoded_bytes: Vec<u8> = base64_text.into_iter().map(|b| b ^ key).collect();
                let text = String::from_utf8(decoded_bytes).expect("Invalid UTF-8.");
                fs::write(file_path, text).expect("Cannot write a new file");
            }
            _ => eprintln!("There is no argument {}, try --help.", *arg),
        }
    }
}
