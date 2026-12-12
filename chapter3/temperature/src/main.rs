use std::io;
fn main() {
    
    

    println!("Enter tempreature: ");
    let mut input=String::new();

    io::stdin().read_line(&mut input).expect("Failed to read input");

    let input:f64=match input.trim().parse(){
        Ok(num) => num,
        Err(_) => return,
    };
    println!("your input is {input}");
    println!("enter convertion to make:");
    println!("1: celsius to fahrenheit.\n2: fahrenheit to celsius.");

    let mut convert=String::new();
    io::stdin().read_line(&mut convert).expect("Failed to read line");
    let convert:i32=match convert.trim().parse(){
        Ok(num) => num,
        Err(_) => return,
    };
    let result=if convert==2{to_celsius(input)}else if convert==1{to_fahrenheit(input)}else{0.0};
    println!("result: {result}");
    


    

    
}

fn to_fahrenheit(f:f64)->f64{
    return (f*9.0/5.0)+32.0;
}
fn to_celsius(f:f64)->f64{
    return (f-32.0)*5.0/9.0;
}