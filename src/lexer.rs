//use std::io;

pub fn categories(text: &str){
    let seperate = text;

    let words: Vec<String> = seperate
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();


    println!("{:?}", words);
}
