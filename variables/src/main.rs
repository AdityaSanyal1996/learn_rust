fn main() {
    //DEFAULT IMMUTABILITY
    let mut x = 5;
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");
    
    //CONSTANTS
    const THREE_HOURS_IN_SECONDS: u32 = 60*60*3; //evaluated at compile-time
    //constants are always immutable and cannot be changed to mutable 
    //Only a specific number of operations are allowed at compile-time
    //We cannot bind a constant to an expression that can change at run-time
    println!("three hours in seconds is:{THREE_HOURS_IN_SECONDS}");

    //SHADOWING

    let y = 5;
    let y = y+1; //we overshadow the previous declaration with this declaration, so the compiler accesses the 
                 //next shadow
    {
        let y = y*2;
        println!("The value of y in the inner scope: {y}");
        //once this declaration goes out of scope, we get back previous shadow variable
        //Shadow is different from "mut" in a way that mut allows to rewrite the contents of the variable without
        //using the "let" keyword. So, shadowing allows a few changes to the variable before it becomes immutable again
        //Another difference is that, shadowing allows us to change the datatype of the variable, so we can reuse the 
        //variable in this way

        let spaces = "    ";
        let spaces = spaces.len();
        println!("Spaces: {spaces}");

        //However if we try to use "mut" here we get an error since mutating a variable's datatype directly is not allowed
        let mut s = "  ";
        s = s.len();
        
    }

    println!("The value of y: {y}");
}
