use std::io;
fn main() {
    let mut input = String::new();
    println!("Enter the position of the desired fibonacci number:");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input: i32 = input.trim().parse().expect("failed to convert to int");

    let result = fibonacci(input);
    println!("result: {result}");
    let result = flags(result);

    println!("asking for the fibonacci number at the position {input} has as result {result}");
}

fn fibonacci(n: i32) -> i32 {
    let mut x = 0;
    let mut y = 1;
    if n == 0 {
        return 0;
    } else {
        for _i in 1..n {
            let z = x + y;
            x = y;
            y = z;
        }
    }
    return y;
}

fn flags(n: i32) -> String {
    if n % 3 == 0 && n % 5 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}
