use std::io;

pub fn lex(){
    println!("Enter the code you want to enter: ");
    
    let mut text = String::new();

    loop {
        let text_input = io::stdin()
            .read_line(&mut text)
            .expect("Couldn't read that shit"); //loops the input part

        if text_input == 0{
            break; // breaks the input when pressed CTRL+D
        }
    }
}
