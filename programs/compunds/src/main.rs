use std::io;
fn main() {
    let mut array: [i32; 10] = [0; 10];

    for i in 0..10 {
        let mut item = String::new();
        println!("Enter value of element #{}", i + 1);
        io::stdin()
            .read_line(&mut item)
            .expect("failed to read item");
        let item: i32 = item.trim().parse().expect("failed to convert");
        array[i] = item;
    }

    let (avg, min, max) = statistics(array);

    println!("average: {avg}\nmin: {min}\nmax: {max}");
}

fn statistics(arr: [i32; 10]) -> (f64, i32, i32) {
    let mut min: i32 = arr[0];
    let mut max: i32 = arr[0];
    let avg: f64;
    let mut sum: i32 = 0;

    for x in arr {
        if x < min {
            min = x;
        } else if x > max {
            max = x;
        }
        sum = sum + x;
    }
    avg = f64::from(sum) / 10.0;
    let tup = (avg, min, max);
    tup
}
