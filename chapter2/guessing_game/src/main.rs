 use std::cmp::Ordering;
 use rand::prelude::*;
 use std::io;
// use is a keyword to bring into the scope a library
// std is the standard library
// :: is an operator equivalent to / when entering a path
// std:: is to go inside the std library
// std::io is to bring into the sscope the io module
// hence, in order to use anything from the io module, it will be used io::
 fn main(){
    println!("Guess the number!");
    let secret_number = rand::rng().random_range(1..=100);
    println!("The secret number is: {secret_number}");

    loop{

    println!("Please input yout guess.");

    // let is a statement to create a variable 
    // variables in rust are inmutable by default
    // rust is statically typed, meaning that types are checked at compilation time, meaning that type inconsistencies stop the build
    // rust is strongly typed, meaning that silent ot implicit type conversion is refused instantly

    // to make it mutable, it is used the keyword mut
    // String::new() creates a new instance of String
    // String is growable and UTF-8 encoded bit
    // hence, this line has created a string type mutable variable bound to a new empty instance of String
     let mut guess = String::new();

      io::stdin()
         .read_line(&mut guess)
         .expect("Failed to read line");

   // parse return a Result type, an enum whose variants are Ok and Err, the operator => indicates which line of code will be executed dependinf of the return of parse
   // in general, a function that has a Result return can follow this structure with the match statement to flow control
   
    let guess:u32=match guess.trim().parse(){
      Ok(num)=>num,
      Err(_)=>continue,
    };
    println!("You guessed: {guess}");

    match guess.cmp(&secret_number){
      Ordering::Less => {println!("Too small!")},
      Ordering::Greater => {println!("Too big!")},
      Ordering::Equal => {println!("You win1");
                         break;}
    }
   }

 }
