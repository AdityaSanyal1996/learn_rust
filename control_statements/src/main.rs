use std::io;

fn main() {
    let number = 6;

    //The conditions in an if-else if-else block are called arms similar to a match expression 
    //an if-else if-else will execute the first condition that it finds true, even if the later the later conditions evaluate 
    //to True logically, Rust will stop execution of the if-else if-else block. We can however multiple ifs, instead of else if 
    //if we want multiple conditions to be evaluate to True

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    //The condition in a if-else if statement must always be a bool or evaluate to a bool. Rust doesn't convert non-empty datatypes 
    //to Boolean values like other programming languages.
    /*if number{  number must be bool, no implicit type conversion to bool in Rust
        println!(...)
    }*/ 

    //We can also if in a let statement, if the condition returns an expression
    let condition = true;
    let number = if !condition {5} else {6};
    println!("Number results to : {number}");

    //The following statement is not allowed as the datatypes in the if and else arms don't match
    //Rust needs to know definitively what datatype is being passed onto a variable, because it wouldn't be possible for Rust 
    //to check that during compile-time. Knowing the type of a variable helps the Rust compiler detect whether the type of number is 
    //valid everywhere else in the code during compilation and it cannot do that during run-time. That would mean fewer checks for our
    //code, plus the compiler would become very complicated if it has to maintain a track of hypothetical types for any variable. 
    //let number = if condition {5} else {"six"}; 

    
    //Loops
    //Rust allows three kind of loops -> loop, for, while
    //loop-> Runs the code inside the loop indefinitely before we tell it to stop using the break keyword
    let mut counter = 0;

    let result = loop { //loop can return values
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The result is {result}");

    //Disambiguating with loop labels
    //If you have loops within loops, break and continue apply to the innermost loop at that point. Rust gives us the functionality
    //of using loop label that begin with a single quote and then apply the break or continue statements on them
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");


    //Streaming conditional loops using while
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");

    //Looping through a collection with for
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }


    //looping through a range of number and reversing the range using the "rev" keyword
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");

    //let conversion = temp_conversion();
    //println!("{conversion}");

    fibonacci();
}
//Some practice questions
fn temp_conversion() -> String{ //since we are taking input inside the fn, we don't need to pass any parameters to the function
    loop{
        println!("Do you want to convert from Farenheit to Celsius?(true/false)");
        let mut temp = String::new();

        
        let mut fahrenheit_to_celsius = String::new();
        io::stdin()
            .read_line(&mut fahrenheit_to_celsius)
            .expect("failed to read line");
        
        let fahrenheit_to_celsius: bool = match fahrenheit_to_celsius.trim().parse(){
            Ok(boolean) => {
                boolean
            },
            Err(_) => {
                println!("Enter either true or false");
                continue;
            }
        };
        

        'Conversion: loop{
            if fahrenheit_to_celsius{
                
                println!("Enter the temp in Farenheit: ");
                io::stdin()
                    .read_line(&mut temp)
                    .expect("Failed to read temp from the user");
                
                let temp: f32 = match temp.trim().parse(){
                    Ok(num) => {
                        num
                    },
                    Err(_) => {
                        println!("Enter a numerical value");
                        continue 'Conversion;
                    }
                };
                
                let result: f32 = (temp-32.0) * 5.0/9.0;
                println!("{temp}F in celsius: {result}C");
                break 'Conversion;
            } else{
                
                println!("Enter the temp in Celsius: ");
                io::stdin()
                    .read_line(&mut temp)
                    .expect("Failed to read temp from the user");

                let temp: f32 = match temp.trim().parse(){
                    Ok(num) => {
                        num
                    },
                    Err(_) => {
                        println!("Enter a numerical value");
                        continue 'Conversion;
                    }
                };
                
                let result: f32 = temp*9.0/5.0 + 32.0;
                println!("{temp}C in celsius: {result}F");
                break 'Conversion;
            }
        }
        let mut again = String::new();
        println!("Do you still want to convert?");

        io::stdin()
            .read_line(&mut again)
            .expect("Failed to read line");
        
        if again.trim() == "y"{
            continue;
        } else {
            return String::from("Stopping Converter..");
        }
    
    }
}

fn fibonacci() -> i32{
    
    
    loop{
        let mut n = String::new();    
        println!("Enter the value of n: ");
        io::stdin()
            .read_line(&mut n)
            .expect("Failed to read the line");
        
        let n: i32 = match n.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Enter an integer numerical value");
                return 0;
                
            }
        };
        if n < 1 { 
            println!("Enter a value greater than 0");
            continue;
        }

        let mut prev: i32 = 0;
        let mut curr: i32 = 1;

        for pos in 0..n {
            if pos == 0 {
                prev = pos;
            } else if pos == 1 {
                curr = pos;
            } else {
                let temp = curr; //does not need to be mutable as we are initializing this everytime the loop enters this arm
                curr = curr + prev;
                prev = temp;
            }

        }
        println!("{curr}");
        let mut again = String::new(); 
        println!("Do you want to go again?(y/n)");
        io::stdin()
            .read_line(&mut again)
            .expect("Failed to read line");

        if again.trim() == "y" {
            continue;
        }
        else{
            break 0;
        }
    }



}   