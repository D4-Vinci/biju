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
    println!("DEBUG: Exited loop! Caught {} bytes", text.len());

    text //providing an output to the main file as the mod
}
