/*
the option to include a debugging information
formatting must be explicitly included
 */
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
fn main() {
    /*
    WITHOUT STRUCTS
     */
    let width1 = 30;
    let height1 = 50;

    println!(
        "the area of the rectangle is {} square pixels.",
        area(width1, height1)
    );
    /*







    WITH TUPLE
     */
    let rect1 = (30, 50);
    println!(
        "The area of the rectangle is {} square pixels",
        area_tuple(rect1)
    );
    /*








    WITH STRUCT
     */
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        area_struct(&rect1)
    );

    /*
    the :? in {rect1:?} indicates that must be used
    a form of output formatting called debugging, and
    for that formatting to be avaiable it is used the
    declaration made at the start of this file

    :#? is other format to use
     */
    println!("rect1 is {rect1:?}");
    /*



    we can also use the debug! macro to print the value of an expression, but
    since the debug! macro takes ownership and gives it back, when using it to print the instance of an struct, it is better to pass a reference
     */
    dbg!(&rect1);
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
/*

why do I have to pass a reference as paremeter
to the function when using an struct but when
using a tuple I can pass the variable itself?

My guess is that the tuple type implements
the copy trait and structs dont
*/
fn area_struct(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
