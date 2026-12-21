mod lexer;

fn main() {
    println!("Hello, world! Enter something \n");

    lexer::lex(); //calling the lexer file
    
    //NOW MAKE IT POSSIBLE TO MAKE THE LEXER CHOP UP THE TEXTS
    
    let saved_code = lexer::lex();

    println!("\n{}", saved_code);
}
