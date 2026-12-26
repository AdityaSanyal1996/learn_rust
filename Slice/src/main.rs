//A slice lets users refer to a contiguous sequence of elements in a "collection".
//It is kind of a reference and doensn't have ownership.
//
//Suppose we have String with words and spaces and we want to return the first word in the String.
//Let's see what it will look like if we don't use Slices.

fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes(); //Since, we have to check through the String character by character,
                              //we shall first convert the string reference to bytes.
                              //If s is a reference, why is it that we can convert a mem address
                              //to bytes. Well, actually Rust automatically deferences a pointer 
                              //converts it to utf-8 encoded string and binds it to the bytes
                              //variable, which is also a pointer and contains the length of the 
                              //String. In rust we call it a "fat pointer". 

    //We then create an iterator over the array of bytes using .iter() and then pack the array
    //elements with their respective indices together inside a tuple with .enumerate(). The
    //enumerate function return the reference to the array element, therefore &item
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' { //using a byte literal to match with the item 
                          //Rust again automatically deferences the item variable which contains 
                          //a memory address to the String byte element. Otherwise, we would have 
                          //to write *item == b' '
            return i;
        }     
    }
    s.len() //if there are no spaces, we return the length of the entire word
}

fn main() {
    //we return a "usize", but it doesn't really have any signifance for the String. We have only 
    //referenced a String mem block and got the index of the first space, but what if the String
    //changes. i is not connected to the state of the String and everytime the String changes, we
    //might have to rerun the function again to get the integer value, which by itself is also
    //unimportant. To solve this issue, we can refer to a part of collection like String using
    //String Slices. 
    //
    let s = String::from("hello world");

    let hello = &s[0..5]; //5 is not included 
    let world = &s[6..11]; //at 5 we have got space
                           //internally "world" pointer stores the starting index byte and the length of
                           //the slice i.e. 5
    // if we don't specify the starting index, Rust assumes we want to start index 0

    let s = String::from("hello");

    let slice = &s[0..2];
    let slice = &s[..2]; //does the same as before

    //Similarly, if don't specify the ending_index, Rust will set it last index of the String
    
    let s = String::from("hello");

    let len = s.len();

    let slice = &s[3..len];
    let slice = &s[3..];

    //If we don't specify either, Rust will assume its -> 0..len
    
    let s = String::from("hello");

    let len = s.len();

    let slice = &s[0..len];
    let slice = &s[..];
    //String slices must occur at valid utf-8 character boundaries. Trying to create a slice in the
    //middle of a mutlibyte character will result in error. 

    
    let s1 = String::from("hello world");
    let word = sliced_first_word(&s1);

    println!("the first word is: {word}");


    //Why are slices more helpful than the previous implementation?
    let mut s = String::from("hello");

    let word = sliced_first_word(&s);
    //s.clear(); //This will give us an error, bcz the Rust compiler will not let the code compile 
               //It is bcz, word still contains a reference to a part of s. Technically, word takes
               //an immutable reference to s while clear() implicitly tries to take a mutable
               //reference to s. We have previously learnt that Rust doesn't allow a mutable(clear) and
               //immutable reference(word) of the same variable to exist at the same, therefore it solves
               //a major class of problems. 

    println!("the first word is: {word}");

    let my_string = String::from("hello world");

    // `first_word` works on slices of `String`s, whether partial or whole.
    let word = sliced_first_word(&my_string[0..6]);
    let word = sliced_first_word(&my_string[..]);
    // `first_word` also works on references to `String`s, which are equivalent
    // to whole slices of `String`s.
    let word = sliced_first_word(&my_string);

    let my_string_literal = "hello world";

    // `first_word` works on slices of string literals, whether partial or
    // whole.
    let word = sliced_first_word(&my_string_literal[0..6]);
    let word = sliced_first_word(&my_string_literal[..]);

    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word =sliced_first_word(my_string_literal);
    

    //We can use slices in other collections as well, such as arrays

    let a = [1, 2, 3, 4, 5];

    let slice = a[1..3];
    assert_eq!(slice, &[2, 3]); //Rust will panic if this fails. slice is basically &[i32], which
                                //is an integer slice.


    //The concepts of Ownership, Borrowing and Slices help Rust provide a memory safe coding
    //experience to the users. Rust being a low-level language provides control over mem, but at
    //the same time handles deletion of pointers and mem blocks once they go out of scope. 

}

//Now, instead of writing &String, we can simply write &str. Because, a whole String can be 
//considered the whole slice of a String datatype. This is called Deref Coercions in functions and
//methods. This also makes our function a lot more general and Rust allows us to do that without
//any issues. 
fn sliced_first_word(s: &str) -> &str { //string slices are denoted by "&str". 
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]

}










