use std::io;

pub fn lex() -> String{  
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

    text //providing an output to the main file as the mod

}

pub fn categories() {
    let mut seperate = String::new();
    
    let mut words: Vec<String> = Vec::new();

    for word in seperate.split_whitespace(){
        words.push("{word}".to_string());                   //taking in the separate words
    }

    println!("{:?}", words);
}
