#[derive(Debug, PartialEq)]
enum Tokens {       //Putting in the specific things
    Number(i32),    //that will be considered as the
    Word(String),   //different classes for different things
    Symbol(char),
    Unknown(char)   //Might add more such as keywords
}

pub fn categories(text: &str){
    let seperate = text;

    let words: Vec<String> = seperate
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();


    println!("{:?}", words);
}
