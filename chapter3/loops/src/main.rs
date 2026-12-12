fn main() {
   let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    let mut number=10;
    while number !=0{
        println!("{number}");
        number-=1;
    }
    println!("LIFTOFF!!!");

    let a =[10, 20, 30, 40, 50];
    let mut index=0;

    while index<5{
        println!("the value is: {0}", a[index]);
        index+=1;
    }
    // it is not an index, but some kind of reference to the index's value
    for element in a {
        println!("{0} in for", element);
    }
    // looks like it exludes the upper value
    for number in (1..11).rev(){
        println!("{number} using range");
    }
}

/*
fn counter_to_ten(x:u32)->u32{
    let mut x=x;
    loop{
        x+=1;
        if x==10{
            
            return x;
        }
    }
}
*/