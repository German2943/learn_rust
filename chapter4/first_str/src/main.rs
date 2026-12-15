use std::io;
fn main() {
    let mut str = String::new();
    io::stdin()
        .read_line(&mut str)
        .expect("failed to read line");
}

fn first_word(str: &String) -> usize {
    //this converts the string into an
    //array of bytes
    let bytes = str.as_bytes();
    //

    //

    //

    //the iter method returns each element in a
    //collection
    //enumerate wraps the result of iter
    //and returns each element as part of a
    //tuple instead
    //the first element of the tuple is the index
    //the second one is a reference to the element
    //in iter
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    str.len()
}
