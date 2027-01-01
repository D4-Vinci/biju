#[derive(Debug, PartialEq)]
pub enum Tokens {       //Putting in the specific things
    Number(i32),    //that will be considered as the
    Word(String),   //different classes for different things
    Symbol(char),
    Unknown(char)   //Might add more such as keywords
}

pub fn categories(text: &str) -> Vec<Tokens>{
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    
    while let Some(&ch) = chars.peek() {
        match ch {
            c if c.is_whitespace() => { //Checks for whitespace
                chars.next();           //Skips if it is a whitespace
            }
        
            '0'..='9'=>{                                    //Checks if the current character
                let mut num_str = String::new();            //is digit of consicutive digits
            
                while let Some(&digit) = chars.peek() {
                    if digit.is_ascii_digit(){
                        num_str.push(digit);
                        chars.next();                       //Consumes the very next digit
                    }
                    else{
                        break;
                    }
                }

                let num = num_str.parse::<i32>().unwrap();
                tokens.push(Tokens::Number(num));           //Pushing this into the vector
            }
        
            'a'..='z'|'A'..='Z' =>{
                let mut word = String::new();

                while let Some(&letter) = chars.peek(){
                    if letter.is_ascii_alphabetic() {
                        word.push(letter);
                        chars.next();                       //Consume next digit
                    }
                    else{
                        break;
                    }
                }
                tokens.push(Tokens::Word(word));
            }

            '+'|'-'|'*'|'/'|'='|'%'|'{'|'}'|'('|')'|'!'|'"'|'\'' => {
                tokens.push(Tokens::Symbol(ch));             //Just catch special characters
                chars.next();
            }

            _=>{
                tokens.push(Tokens::Unknown(ch));
                chars.next();
            }
        }
    }


    tokens
}
