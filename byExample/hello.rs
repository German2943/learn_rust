fn main(){
    
    println!("Hello World\nI am a Rustcean!");
    println!("{1}{0}", 4, 3);
    println!("base 2: {:b}", 2);
    println!("{:>5}", 1);
    println!("{:0>5}", 1);
    println!("{:<5}", 1);
    println!("{:z<5}", 1);

    println!("{number:0>width$}", number=1, width=5);
    println!("My name is {0}, {1} {0}", "James", "Bond");


    
}