fn main() {
    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1"),
    };
    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1"),
    };

    let home = IpAddrKind::V4s(String::from("127.0.0.1"));

    let loopback = IpAddrKind::V6s(String::from("::1"));
    let home = IpAddrKind::V4u8(127, 0, 0, 1);
    let m = Message::Write(String::from("Hakita"));
    m.call();
}
enum IpAddrKind {
    V4,
    V6,
    V4s(String),
    V6s(String),
    V4u8(u8, u8, u8, u8),
}

struct IpAddr {
    kind: IpAddrKind,
    address: String,
}
enum Message {
    Quit,
    /*

    the following is the closest one to an struct
    with named fields
     */
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
impl Message {
    fn call(&self) {}
}
