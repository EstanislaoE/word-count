use std::env; 
use std::fs::File; 
use std::io::{self, Read};

fn main(){
    //collect command-line arguments 
    let args: Vec<String> = env::args().collect(); 

    if args.len() != 2 {
        println!(
            "Usage: cargo run <file_path>"
        ); 
        return; 
    }

    let file_path = &args[1]; 
    println!("Read file: {}", file_path ); 

    //Read the file contents 
    let mut file = match File::open(file_path){
        Ok(file) => file, 
        Err(err) => {
            println!("ERROR opening file: {}", err);
            return; 
        }
    }; 

    let mut contents = String::new(); 
    if let Err(err) = file.read_to_string(&mut contents){
        println!("ERROR reading file: {}", err); 
        return; 
    }

    //count words 
    let word_count = count_words(&contents);
    println!("word count: {}", word_count); 

}

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()

}