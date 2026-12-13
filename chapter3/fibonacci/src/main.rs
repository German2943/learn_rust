use std::io;
fn main() {
    println!("Enter nth number of fibonacci to find: ");
    //String() is a function call, String is a class
    let mut n=String::new();
    
    io::stdin().read_line(&mut n).expect("Failed to read line");
    let n:i32=match n.trim().parse(){
        Ok(num) => num,
        Err(_) => return,
    };
    println!("your input: {n}");
    let mut prev1=1;
    let mut prev2=0;
    let mut current=0;
    if n<=1{
        println!("{n}");
        return;
    }
    for _iteration in 2..n+1{
        current=prev1+prev2;
        prev2=prev1;
        prev1=current;
    }
    println!("fibonacci at iteration number {n}: {current}");

}
