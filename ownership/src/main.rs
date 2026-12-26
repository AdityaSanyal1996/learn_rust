//The concept of ownership generally comes when it comes to heap memory
//We shall use the String datatype instead of using string literals, as string literals are fixed size and don't change
//That makes them perfect for stack memory, but ownership is about solving "double free error" issues
//When we create a string using the String datatype, it creates a memory block in the heap bcz "String" values are not 
//fixed length and can dynamically change, and therefore need dynamic allocation at run-times.  

fn main() {
    //Here s1 is the owner of the Block that contains "hello"
    //The moment we assign s1 to s2, the ownership changes and Rust drops the variable s1 using the "drop" function
    //If both s1 and s2 are pointed at "hello", Rust would have to free the same memory block twice, which is not possible and
    //is an error. Therefore, Rust doesn't allow implicit shallow copy 
    let s1 = String::from("hello");
    let s2 = s1; //This is called a "move", where the mem block moved from s1 to s2 in Rust
    //s1 is dropped and no more valid
    //Rust drops s2, when the program ends

    //Another example
    //when we reassign a heap memory block to s, Rust drops the prev memory block and binds s to the new mem block
    //Therefore inversely, a memory block is dropped when its owner changes its data
    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");

    //If we do want to create a deep copy of a mem block, it must be done with a "clone" method
    let s1 = String::from("hello");
    let s2 = s1.clone(); //clone is rarely used and its presence in a codebase indicate an arbitrary operation where something 
                         //different is happening, as it can generally be very expensive to perform.

    println!("s1 = {s1}, s2 = {s2}"); 

    //Why doesn't this work on integers
    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");
    //It is because certain datatypes in Rust have a "Copy" trait, that work on Stack-only datatypes. It is bcz these
    //datatypes have a fixed length of known size, copying it to another variable cost negligible compute, so there is 
    //no difference between deep copying and shallow copying here and are stored on stack memory
    //Rust won’t let us annotate a type with Copy if the type, or any of its parts, has implemented the Drop trait.
    //Types with the Copy trait
    //1.All the integer types, such as u32.
    //2.The Boolean type, bool, with values true and false.
    //3.All the floating-point types, such as f64.
    //4.The character type, char.
    //5.Tuples, if they only contain types that also implement Copy. For example, (i32, i32) implements Copy, but (i32, String) does not.

    //Ownership and Functions
    //When we pass a String variable to a function, it changes ownership and "hello" gets moved into the function from s
    //So, after passing s as an argument to a function, Rust drops s and binds "hello" to the function, which is dropped after the execution of the function

    let s = String::from("hello"); //s comes into scope and is bound to memory block containing "hello"

    takes_ownership(s); //
    let x = 5;

    makes_copy(x); //x doesn't move into the function bcz x is an i32 and it implements the Copy trait


    //Return values and Scope
    //Returning values from a function can also transfer ownership
    let s1 = gives_ownership(); //the gives_ownership fn gives ownership of a memory block bound to a function variable to a variable in the main global scope, dropping its own variable
                                //some_string in the process

    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);  //takes_and_gives_back fn takes ownership of a mem block from a variable s2, binds it to a function variable and then returns the ownership of the 
                                        //same mem block to another variable s3 in the main global scope. So, in this process Rust drops s2, then it drops some_string in the fn and finally
                                        //Rust drops s3 and the mem block after the program execution ends 

}

//Here mem block from s gets moved to some_string inside the function
fn takes_ownership(some_string: String) {
    println!("{some_string}");
}
//The mem block is dropped after then function ends

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownership() -> String {
    let some_string = String::from("Hello");
    some_string
}

fn takes_and_gives_back(some_string: String) -> String {
    some_string
}

