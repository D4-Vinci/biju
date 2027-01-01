use std::io;

mod error_sheet;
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

    let tokens = lexer::categories(&text); //calling the lexer file
    
    println!("{:#?}", tokens);
    println!("DEBUG: Exited loop! Caught {} bytes", text.len()); //showing count of the data
                                                                 //characters
    let error = error_sheet::lexing(&tokens);
    println!("{} errors were found", error);
    
}
