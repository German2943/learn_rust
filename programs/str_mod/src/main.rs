use std::io;
fn main() {
    let mut str = String::new();
    println!("Enter your input: ");
    io::stdin()
        .read_line(&mut str)
        .expect("failed to read input");
    let moded = trimmier(str.clone());
    println!("trimmed: {moded}");
    let moded = reverser(str.clone());
    println!("reversed: {moded}");
    let moded = uppercase(str.clone());
    println!("uppercased: {moded}");

    let moded = borrow_trim(&str);
    println!("borrwed trimmed: {moded}");
    let moded = borrow_rever(&str);
    println!("borrwed reversed: {moded}");
    let moded = borrow_upper(&str);
    println!("borrwed uppercased: {moded}");

    println!("original: {str}");
}

fn trimmier(s: String) -> String {
    let s = s.trim();
    let s = String::from(s);
    s
}
fn reverser(s: String) -> String {
    let rever = s.chars().rev().collect();
    rever
}

fn uppercase(s: String) -> String {
    let s = s.to_uppercase();
    s
}
fn borrow_trim(s: &str) -> String {
    let s = String::from(s);
    let s = s.trim();
    let s = String::from(s);
    s
}
fn borrow_rever(s: &str) -> String {
    let s = String::from(s).chars().rev().collect();
    s
}

fn borrow_upper(s: &str) -> String {
    let s = String::from(s).to_uppercase();
    s
}
