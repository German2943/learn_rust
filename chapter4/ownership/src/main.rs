fn main() {
    /*
    A string is a sequence of characters, and each
    character needs a memory adress to be stored.
    Hence, a string variable actually just stores the
    pointer where the first character of the sequence is
    stored plus the lenght and capacity information of
    the whole String

    As a consequence, the second assignment made here holds
    a problem, which is that it would make the same memory
    adress to have two variables that "owns it". When Rust
    determines that a variable is out of scope, automatically
    calls a function to clean up the heap memory used, but
    since s1 and s2 reference the same memory adress, it
    would cause to free memory twice, which is in itself
    a memory insecurity and bug provoking. So Rust, in order
    to prevent that, renders the s1 variable as no longer
    valid, therefore, only s2 is the one that owns the heap
    memory address where the string is stored
     */
    let s1 = String::from("str1");
    //this is known as a move, s1 has been moved into s2
    let s2 = s1;

    // to deeply copy a heap value, we can use clone method

    let s3 = String::from("yo");

    let s4 = s3.clone(); //this creates an exact copy

    /*
    however, this is valid, since integers have a known
    size at compilation time and live in the stack,
    meaning that there is no purpose in using clone or
    making x invalid once y is assigned since these
    assignments create an exact copy of the value of 5
    and binnds it to y.
    This is known as the implementation of the "Copy" trait
    which is aviable for scalar types and types that do not
    require heap allocation
     */
    let x = 5;
    let y = x;
    println!("{y}");
    println!("{s2} {s3} {s4}");

    let s = String::from("hello"); //s comes into scope

    takes_ownership(s); // s's value moves
    // moves into the
    //function
    // s is no longer
    //valid

    let z = 7; // x comes into scope
    makes_copy(z); // i32 implements copy,
    // so x does not move into
    // the function, so x is still
    // valid

    let s5 = gives_ownership(); //ownership  over the string in heap made
    // by the function is handed over

    let s6 = String::from("hello"); //s6 comes into scope

    let s7 = takes_and_gives_back(s6); //s6 is moved into the
    //function, then the
    //ownership (moves) into
    //s7, s6 is no longer valid
    let s9 = String::from("world");

    let (s8, len) = calculate_length(s9);
}
// x goes out of scope, then s. Since s's value was moved,
// nothing special happens

//s5 and s7 go out of scope and are dropped. s6 was moved, so when goes out of scope
//, nothing else happens

fn takes_ownership(some_string: String) {
    println!("{some_string}");
} //here, some_string goes out of scope and drop is called.
//the heap memory for the string is freed

fn makes_copy(some_int: i32) {
    println!("{some_int}");
} //here, some_int goes out of scope, nothing special happens

fn gives_ownership() -> String {
    //will move its return to the variable it is bind to
    // so the ownership over the heap memory allocated
    // goes from the some_string variable to the one
    // the function is called upon
    let some_string = String::from("yours");
    some_string
}

fn takes_and_gives_back(a_string: String) -> String {
    // takes the ownership over the heap memory that belongs
    // to the string variable used as argument of the function call
    a_string
    //returns the same string in the argument and moves out of the function
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
