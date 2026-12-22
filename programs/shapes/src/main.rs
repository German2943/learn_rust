struct Rectangle {
    width: u32,
    length: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.length * self.width
    }
    fn can_hold(&self, rec: &Rectangle) -> bool {
        self.length > rec.length && self.width > rec.width
    }
    fn square(value: u32) -> Self {
        Rectangle {
            width: value,
            length: value,
        }
    }
}
fn main() {
    let rect = Rectangle::square(10);

    let rect2 = Rectangle {
        width: 5,
        length: 2,
    };
    println!(
        "the Rectangle has an area of {0} squared pixels, and the answer to whether it can or not hold the second rectangle is {1}",
        rect.area(),
        rect.can_hold(&rect2)
    );
}
