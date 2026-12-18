use std::io;
fn main() {
    let mut input = String::new();
    let mut option = String::new();
    println!("Select:");
    println!("1. celsius to fahrenheit");
    println!("2. fahrenheit to celsius");
    io::stdin()
        .read_line(&mut option)
        .expect("Failed to read line");
    let option: i32 = option.trim().parse().expect("failed to convert");

    println!("Enter the temperature value: ");
    io::stdin()
        .read_line(&mut input)
        .expect("failed to read input");
    let input: f64 = input.trim().parse().expect("failed to convert");

    let result = if option == 1 {
        celsius_to_fahrenheit(input)
    } else {
        if option == 2 {
            fahrenheit_to_celsius(input)
        } else {
            0.0
        }
    };

    println!("the result is {result}");
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}
