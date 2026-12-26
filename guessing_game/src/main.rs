use std::io; // The "prelude" to the code, where we import important modules from the standard
             // library
use std::cmp::Ordering; //Ordering is a enum whose variants can be used to compare values             
use rand::prelude::*; //The prelude module in rand crate contains the most commonly used functions 
//The * indicates that it is a glob import and imports all modules within the rand::prelude module

fn main() {
    println!("Guess the number"); // ! after println indicates that it is a function macro

    let mut secret_number = rand::rng().random_range(1..=10);

    

    let mut guess = String::new(); //since variables in rust are immutable by default, mut before a 
                                   //variable name indicates that the variable is mutable
                                   //The variable guess is bound to the String object
                                   //::new() -> denote that new is an associated function of the
                                   //string type 

    loop{
        println!("Guess the number between 1 and 10");
        println!("Pls enter your guess");

        guess.clear();// whenever we mutate a string variable, it appends to that string instead of overwriting 
        // This can add escape sequences and cause our parse() method to fail. To solve this we can clear the contents
        // of the string block with every loop
        //We can also declare the guess variable inside the loop, but that would mean repetitive allocation logic

        io::stdin() //also written as std::io::stdin is an instance that handles user terminal input
            .read_line(&mut guess) // read_line assigns the user input to the variable guess as a full
                                // string
            .expect("Failed to read line");  
        // &mut guess -> we use the & to pass the value as reference as passing directly creates a copy
        // of the variable. We use mut again bcz by default references are immutable in rust.
        //.expect handles a potential failure with this operation, returning the string argument
        //The read_line function returns a "Result" value. Result is an "enum", which is a type that
        //can contain multiple possible states(variants). In this case, Result can be either Ok or Err
        //Ok -> successful, Err->unsuccessful. If we don't write the expect statement, rust will give
        //us a warning that we didn't use the enum Result from the read_line function 
        //btw the above code is a single line of code->io::stdin():read_line().expect();
        
        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num, // basically if the result of the above operation yields say Ok(32), then just return the number
                            // num is not a keyword and can be replaced with any other variable name 
            Err(_) => { // Err(_) -> the underscore catches all errors but doesn't bind it to a variable
                        // can be bound to a variable for later use using Err(e)
                println!("Please enter a numerical value between 1 and 100..");
                continue;
            },
        };   
        //Since, guess is a string, Rust cannot compare an integer with a string and therefore we need to use typecasting
        //:u32 -> is an annotation for "guess" indicating that it must contain an 32 bit unsigned integer
        //trim() is a string method that removes whitespaces or escape sequences from a string
        //parse() is a string method that can be used to convert a string to any type, based on the annotation done before
        //Fortunately, since guess is u32 integer, Rust will infer that secret_number is a u32 integer as well during comparison
        //Since, the parse method will not work on non-numerical data, it can return an error and therefore returns the "Result" enum
        //We can then use the expect() method of the "Result" enum to handle exceptions

        println!("You guessed {guess}"); //{guess} acts like a format stringify!
                                        //can also be println!("You guessed {}",guess);

        //function macros are used for compile-time checking on rust syntax
        //normal function only allow set number of typed parameters, whereas function macros allow any
        //number of parameters. This helps to inspect your code for errors before even running it

        match guess.cmp(&secret_number){ //a "match" expression consists of a few arms, each of which contains a pattern 
            Ordering::Less => println!("Too Small!"), // to match against
            Ordering::Greater => println!("To Big"),
            Ordering::Equal => {
                println!("You Win!");
                println!("Secret Number: {secret_number}");
                let mut ask = String::new();
                println!("Do you want to play again?(y/n)");
                io::stdin()
                    .read_line(&mut ask)
                    .expect("Failed to read line");
                if ask.trim() == "y" {
                    secret_number = rand::rng().random_range(1..=10);
                    continue;
                } else{
                    break;
                }
            }
        }
        //cmp function returns a enum which the match expression matches against its arms and performs a next step using the
        // "=>" expression for each arm
        //Rust makes sure that we handle all patterns for better code writing

        
    }

}
// Generating a secret number