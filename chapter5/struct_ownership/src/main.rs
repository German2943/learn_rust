/*
this code is meant not to compile
 */
struct User {
    active: bool,
    /*
    storing references in structs will require
    lifetimes
     */
    username: &str,
    email: &str,
    sign_in_count: u64,
}
fn main() {
    let user1 = User {
        active: true,
        username: "someone123",
        email: "someone@example.com",
        sign_in_count: 1,
    };
}
