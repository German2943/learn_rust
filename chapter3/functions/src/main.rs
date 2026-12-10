fn main() {
    println!("Hello, world!");
    another_function(6);
    print_labeled_measurement(10, 'm');
    
    let x:i32={
        let x=3;
        // if you want a expression to be the value evaluated to of a new scope block, the line must not end in ;
        x+1
    };


    println!("{x}");

    println!("five: {f}", f=five());
    println!("plus one: {f}", f=plus_one(five()));
    
}
                    // parameter type must be declared
fn another_function(x: i32){
    println!("the value of x is {x}");

}

fn print_labeled_measurement(value: i32, unit_label:char){
    println!("The measurement is : {value}{unit_label}");
}

fn five()-> i32{
    5
}

fn plus_one(x:i32)->i32{
    x+1
}
