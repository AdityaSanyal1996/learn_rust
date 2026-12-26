fn main() {
    //We have already looked at integer data type with isize and usize, 
    //Rust allows float values as well and they are always signed and default to f64 
    let x = 2.0; // f64

    let y: f32 = 3.0; // f32

    //Rust provides us with the basic arithmetic operations
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;

    //Boolean values are a byte long
    let t = true;

    let f: bool = false; // with explicit type annotation

    //Characters('single quotes') are one of the primitive datatypes and follows a unicode scalar value 
    //By default they are 4 bytes long and include accented letters such as Emojis, Chinese, Japanese and Korean

    let c = 'z';
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';

    //Compound Types
    //Rust has two primitive compound types -> Tuples and Arrays
    //Tuples can group together multiple values of varying datatypes, however once declared they cannot grow or 
    //shrink in size

    let tup: (i32, f64, u8) = (500, 6.4, 1);

    let (x, y, z) = tup; //We use a pattern matching to get the individual values of the tuple 
                         //This is called destructuring

    println!("The value of y is: {y}");
    // We can also access value using their indices that start with 0 with the dot notation .index
    let five_hundred = tup.0;

    let six_point_four = tup.1;

    let one = tup.2;
    // A tuple without any value is called a unit
    //The value and its corresponding type is denoted by () and represent an empty return value or type
    //Expressions implicityly return () when they don't return any other value

    //Arrays

    let a = [1, 2, 3, 4, 5];
    //Arrays are also a collection of values but of the same datatype and with a fixed length
    //Arrays store data on the stack and not on the heap
    let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];

    //Arrays should be used when size of the group is supposed to be fixed               
    let a: [i32; 5] = [1, 2, 3, 4, 5]; //can be annotated this way with a: [type; length]
    //You can also initialize an array to contain the same value for each element by specifying the initial value,
    //followed by a semicolon, and then the length of the array in square brackets
    let a = [3; 5]; //-> [3, 3, 3, 3, 3]
    let a = [1, 2, 3, 4, 5];

    let first = a[0];
    let second = a[1];

    //While trying to access an index that is bigger than the length of the array, Rust even after being a low-level
    //language provides us with run-time panic. Rust exits the execution instead of allowing it to go any further.
    //A compile-time check is not possible in this scenario because for user input indices, the compiler can never
    //know what value the user will input during execution(run-time)


}