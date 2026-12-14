use std::collections::{HashMap, HashSet};
fn main() {
    let list: Vec<&str> = vec!["a", "b"];
    println!("{:?}", list);
    println!("{}", list[0]);

    //set
    // non-indexed collection that cannot repeat items
    let my_set: HashSet<&str> = vec!["tucson", "3"].into_iter().collect();

    println!("{:?}", my_set);

    // maps
    let mut my_map: HashMap<&str, i32> = vec![("Carol", 40)].into_iter().collect();
    my_map.insert("Sans", 123);

    println!("{:?}", my_map);

    //loops

    for value in &list {
        println!("{}", value);
    }
    for value in &my_set {
        println!("{}", value);
    }
    for (key, value) in &my_map {
        println!("{}:{}", key, value);
    }

    let mut counter = 0;
    while counter < list.len() {
        println!("{}", list[counter]);
        counter += 1;
    }
    let person = MyStruct::new(String::from("value"), 32);

    println!("{} {}", person.name, person.age);
}

struct MyStruct {
    name: String,
    age: i32,
}

impl MyStruct {
    fn new(name: String, age: i32) -> MyStruct {
        MyStruct { name, age }
    }
}
