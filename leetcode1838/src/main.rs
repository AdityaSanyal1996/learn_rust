
fn main() {
    println!("Hello, world!");
    another_function();
    another_one(5);
    print_labelled_measurement(32, 'm');

    //Function bodies are made of statements and optionally end in expressions.
    //Rust makes this distinction between expression and statements bcz Rust is an expression based language
    //Statement -> Statement is a line of code that perform an action but doesn't result into a value.
    //Expressions -> Expressions evaluate to a resulant value
    //The following is a statement
    let y = 6; //It doesn't result to a value and only binds y to the integer 6(by default i32)
    //let x = (let y = 6); is wrong as let doesn't return anything
    //In C and Ruby, assignment returns the assigned value but not in Rust(x=y=6 is not allowed in Rust)
    

    //The following is an expression as the curly braces result to a value 6(notice no semicolon at the end)
    let y = {
        let x = 3;
        x+1
    };
    println!("The value of y using expression: {y}");
    //Expressions such 5+6 is an expression, calling a function is an expression, calling a macro is an expression, a new scope
    //created using curly braces is an expression
    //Notice x+1 doesn't have a semicolon bcz expressions don't end in a semicolon and adding a semicolon to the end of an expression
    //converts it to a statement that doesn't return a value

    let number = five();
    println!("The value of number: {number}");

    let result = plus_one(9);
    println!("The result is {result}");
}

//We can define a function anywhere before or after the main function
fn another_function(){
    println!("Another function");
}

//Functions can have parameters inside the parentheses and we must annotate its type during definition
//This is a good part of Rust's design and makes the compiler give helpful messages should an exception occur
fn another_one(x: i32){
    println!("The value of x is {x}");
}
//We can multiple parameters to a function of different types
fn print_labelled_measurement(value: i32, unit_label: char){
    println!("The measurement is {value}{unit_label}");
}

//Functions with return values are allowed in Rust and we only annotate their return types and not names
//The return type annotated is the type of value the function returns upon completion. We can stop execution using a "return" statement
//However, we can also return an expression and Rust handles them implicitly
fn five() -> i32 {
    5 //This is a perfectly valid function in Rust, without any let, return statement and it returns the expression 5
      //since it has no semicolon, it is evaluated as an expression containing the value 5
}

//Another example of this
fn plus_one(x: i32) -> i32 {
    x+1 //This evaluates to the i32 argument given by the user plus one 
}

//This will give us an error
//fn plus_one(x: i32) -> i32 {
//    x+1;
//}
//Since, this function is expected to return an i32 integer but nothing is returned, it gets a unit tuple () which symbolizes the 
//absence of a value
