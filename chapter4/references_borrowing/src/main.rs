fn main() {
    //for &mut s1 declaration to be valid,
    //s1 has to be mutable as well
    let mut s1 = String::from("hello");
    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}");
    let refc = &mut s1;
    change(refc);

    //for some reason, when passing the reference, that
    //is supposed to be an adress to follow and find
    //the data in that address, it is treated as the
    //variable that is referencing itself.
    //my expectation was that it, like a pointer,
    //is an integer since it works as a memory address
    println!("{}", refc);

    //if you have a mutable reference for a value
    //you cannot create another reference for that
    //value

    let mut s2 = String::from("hello");
    //we can use braces to declare mutable
    //references to the same variable BEFORE
    //a mutable reference declaration in the same
    //scope as the original variable's

    {
        let r3 = &mut s2;
        println!("this is r3 {r3}");
    } //r3 goes out of scope, so from this point
    //onwards we can declare another mutable
    //reference

    let r1 = &mut s2;
    println!("this is r1 {r1}");
    let r2 = &mut s2; //would not be valid if there were no usage of s1 before 
    // declaring s2

    // in general, between the declaration of a
    // mutable reference and its usage, there
    // cannot be another reference declared
    // a reference's scope goes from its
    // declaration to the last time it is used
    // so between a mutable reference and its last
    // usage there cannot be another reference
    //declaration to the same variable, neither
    //mutable nor inmutable

    println!("this is r2 {r2}");
}

fn calculate_length(s: &String) -> usize {
    // creating a reference is called borrowing
    s.len()
}

fn change(some_str: &mut String) {
    //doing this is invalid since its signature
    //is not of a &mut type
    //some_str.push_str("world");

    //references are inmutable by default

    some_str.push_str("hihiha");
}
