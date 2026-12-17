#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    /*
    &self is shorthand of self:&Self
    where Self is an alias for the type the impl
    block is addressing

    methods can take ownership over self, borrow
    self inmutable and borrow self mutable


    the distinction between a function and a method
    is merely the function not taking self as first
    parameter
     */
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn width(&self) -> bool {
        self.width > 0
    }
    fn can_hold(&self, other_rec: &Rectangle) -> bool {
        self.width > other_rec.width && self.height > other_rec.height
    }

    /*
    remember that Self is an alias for the type,
    in this case Rectangle
     */
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels",
        rect1.area()
    );
    /*
    a method passes automatically to itself as paremeter the
    inmutable reference to the instance of the
    struct it was defined in, hence, despite when called it does not seem to take arguments, it actually is taking the &self parameter.
     */
    if rect1.width() {
        println!("The rectangle has a nonzero width, it is {}", rect1.width);
    }

    /*
    an associated function is called using the ::
    operator
     */
    let sq = Rectangle::square(3);
}
