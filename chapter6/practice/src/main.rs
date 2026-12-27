use crate::subclass::champion;

#[derive(Debug)]
enum character {
    paladin(subclass),
    tank(subclass),
    druid(subclass),
    cleric(subclass),
}
#[derive(Debug)]
enum subclass {
    divine,
    champion,
    expert,
}

fn main() {
    let character = Some(character::cleric(subclass::divine));

    if let Some(char) = character {
        println!("the caracter is a {char:?}");
    }
    let character = Some(character::paladin(subclass::champion));
    if let Some(character::paladin(sub)) = character {
        println!("the paladin is {sub:?} subclass");
    }
    let character = Some(character::tank(subclass::expert));
    if let Some(character::druid(char)) = character {
        println!("your character is {char:?}");
    } else {
        println!("your character is not an expert druid");
    }
}
