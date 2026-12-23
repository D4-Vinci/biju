use std::io;

mod lexer;

fn main() {
    println!("Enter the program:\n");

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
    lexer::categories(&text); //calling the lexer file
    
    //NOW MAKE IT POSSIBLE TO MAKE THE LEXER CHOP UP THE TEXTS
    
}
