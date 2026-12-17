fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someone"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    //the whole instance must be mutable for the fields to be mutable as well
    user1.email = String::from("anotheremail@gmail.com");
    //the following syntax has the same effect as repeating the syntax field:user1.field for each field
    //user1 is no longer valid since the string in the username field changed its owner to the username field in user2, meaning, it was moved
    let user2 = User {
        email: String::from("anotherexample@gmail.com"),
        ..user1
    };

    /*
    these are tuple structs, they are helpful when you wanna have distiction between tuples but making a whole struct with named fields would be way too verbose or redundant
     */
    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    /*



    now by doing this we have the x, y and z variables coming out of the deconstruction of the instance of Point known as origin
     */
    let Point(x, y, z) = origin;
    /*








    this a unit-like struct
    its usage will remain as an untouched topic until
    chapter10
     */
    struct AlwaysEqual;
    let subject = AlwaysEqual;
}

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
