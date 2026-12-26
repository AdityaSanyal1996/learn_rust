//We have seen through ownership that how passing a variable(containing heap mem) to a function,
//passes its ownership to the function variable. If we want Rust to not pass ownership and at the
//same time return other values after calculation, we can use the calculate_length fn defined below
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)  //returning a tuple containing the passed String mem block and another function variable
}
//The above operation of passing a mem block and getting its ownership back is quite tedious for a concept that
//should be quite simple. Rust helps us solve this issue using "References". Instead of passing the variable as an
//argument, we can pass the reference to that variable. A reference is like a pointer, but it
//carries the address of the mem block bound to a variable using "&".
fn another_calculate_length(s: &String) -> usize { //&String denotes that s is a reference of a
                                                   //String mem block passed to it
                                           //not the original mem block itself. So, we never pass the ownership of 
                                           //the mem block to s. s only contains the address to the
                                           //mem block to get the
                                           //data.
    s.len()
}


fn main() {
    let s1 = String::from("hello");

    let (s2, l) = calculate_length(s1);

    println!("The length of {s2} is {l} letters");
    //The above operation of passing a mem block and getting its ownership back is quite tedious for a concept that
    //should be quite simple. Rust helps us solve this issue using "References"

    let s1 = String::from("hello");
    let l = another_calculate_length(&s1); //s only refers to the value s1 holds and doesn't own
                                           //it. It only points 
                                           //to it like a pointer and not the original owner. This
                                           //is called "Borrowing"
                                           //in Rust

    println!("The length of {s1} is {l} letters");

    //Since s is not the owner, trying to mutate the String mem block by modifying s in the
    //function will obviously result in an error To fix that, we can use mutable references. We
    //obviously need to annotate the original string to mutable, then 
    //instead of &s1, we need to specify &mut s1. This indicates that we are passing a mutable
    //reference of s1 to the fn
    let mut s1 = String::from("hello");
    
    change(&mut s1);

   //However, Rust doesn't allow us to have more than one mutable reference to a variable. It is
   //because of the fact the multiple pointers trying to modify one mem block can lead to race
   //condition called "data race". This leads to undefined behaviour during runtime
   let mut s = String::from("hello");

   let r1 = &mut s;
   
   
   println!("{r1}");

   let r2 = &mut s;
   println!("{r2}");
   //Rust lets us declare another mutable reference after the previous ones are used. Since, we
   //have created more than one mutable reference before using the previous, Rust gives us an
   //error. The rule while working with multiple mutable references is that, after the creation of
   //a mutable reference, we need to use it before creating another mutable reference. Using a
   //previously created mutable reference after the creation of another one is considered unsafe
   //and not allowed by the Rust compiler.
   //One way to solve that is by using scope
   
    let mut s = String::from("hello");

    {
        let r1 = &mut s;
    } // r1 goes out of scope here, so we can make a new reference with no problems.

    let r2 = &mut s;

    //Rust enforces a similar rule for combining mutable and immutable references. This code results in an error:
    
    let mut s = String::from("hello");

    let r1 = &s; // no problem
    let r2 = &s; // no problem
    //let r3 = &mut s; // BIG PROBLEM

    //println!("{r1}, {r2}, and {r3}");
    //Rust doesn't allow mutable references while they are immutable ones existing. It is because,
    //we do not expect an immutable reference to suddenly change to mutable and shows bad code
    //writing. The presence of multiple immutable datatypes isn't a problem as a variable reading the
    //data doesn't affect another one reading from the same mem block
    

    //However, if we use r1 and r2 before the creation of r3 with the intention of not using it
    //again, Rust will allow that. If we use r1 or r2 again after the creation or usage of r3, the
    //Rust compiler will consider the code unsafe and not allow it to run. 
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;

    println!("{r1} and {r2} are being used here");

    let r3 = &mut s;
    println!("{r3}");
    
    //The code below will result in an error as r1 and r2 are being used here after the creation of
    //a mutable reference variable r3. 
    //println!("{r1} and {r2} are being used here");
    //
    //One thing to note is that, these errors are not logical and are meant to force the user from
    //writing unsafe or bad code by the Rust compiler.
    


    //Dangling References or pointers
    //In languages that deal with pointers, it is common to experience the dangling pointers
    //problem, which happens when a mem block referenced by a pointer is deallocated, but the
    //pointer to that mem block remains and is not removed from stack. When trying to reaccess that
    //mem block, the program throws a run-time error as the mem block is invalid.
    //Refer to dangle() fn to see how Rust doesn't even allow us to return pointers in most cases
    //Rule of references
    //1. At any given time, we can have only one mutable reference or any number of immutable references.  
    //2. References must be valid. 
}

fn change(s: &mut String) { //&mut String indicates that the function takes a mutable reference to a String datatype
    s.push_str(" , world");
}

fn dangle() -> String {
    let s = String::from("hello");
    //Rust drops s after the function ends, therefore the mem block s pointed to is also dropped.
    //Therefore, the following line is trying to return the reference to a mem block that doesn't
    //exist anymore. 
    //&s
    //The solution to this would be 
    s 
    //Ownership of the mem block is moved out, s is dropped and nothing happens.
    
}
