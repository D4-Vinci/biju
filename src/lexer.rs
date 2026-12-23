use std::io;

fn lex() -> String {  
    let mut text = String::new();
    loop {
        let text_input = io::stdin()
            .read_line(&mut text)
            .expect("Couldn't read that shit"); //loops the input part

        if text_input == 0 {
            break; // breaks the input when pressed CTRL+D
        }
    }
    println!("DEBUG: Exited loop! Caught {} bytes", text.len()); //showing count of the data
                                                                 //characters
    
    text

}

pub fn categories(){
    let seperate = lex();
    
    let words: Vec<String> = seperate
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    
        println!("{:?}", words);
}
