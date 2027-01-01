use crate::lexer::Tokens;

pub fn lexing(tokens: &[Tokens]) -> i32{            //Puts a read only value into the "tokens"
    //let mut lines = 0;                            //from the enum in lexer.rs
    let mut errors = 0;
        
    for token in tokens{                            //Loops through all the token outputs
        if let Tokens::Unknown(_) = token{          //Checks for all tokes of the
            errors += 1;                            //"Unknown" variant
        }
    }
    errors
    //println!("Lexical error  found at line: {}", line + 1);
}

