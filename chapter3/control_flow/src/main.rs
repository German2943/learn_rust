fn main() {
    let number=7;
    // what comes after the if keyword must be a boolean expression, Rust does not evaluate a condition expecting a zero or non-zero value like C
    if number <5 {
        println!("condition was true");
    }else {
        println!("condition was false");
    }

    let condition=true;
    // here, Shadowing has occured
    let number = if condition {5} else {6};

    println!("The new value of number is: {number}");
}
