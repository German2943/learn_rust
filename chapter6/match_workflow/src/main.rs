enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    Texas,
    Ohio,
}
fn value_in_Cents(coin: Coin) -> u8 {
    /*
    this is a guess beforehand checking documentation
    , enums do not implement the copy trait, so this
    function takes ownership over the Coin instance
    that is passed when calling this function
     */
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}");
            25
        }
    }
}
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    let dice_roll = 9;

    /*



    when you just handle a few cases
    and set a "default" for the rest,
    there are 3 main ways to handle it with
    match


    the first one is the case where you bind
    the expression's value to a name
    you choose and use it
     */
    match dice_roll {
        3 => add_hat(),
        7 => remove_hat(),
        //other is a choosen placeholder name, not
        //a keyword
        other => move_tiles(other),
    }

    /*
    the second one is the case when you do
    not want to bind (hence not use) the value
    of the expression, so you write the _ placeholder
     */
    match dice_roll {
        3 => add_hat(),
        7 => remove_hat(),
        _ => reroll(),
    }
    /*
    the third case is when you do not want either
    bind the value of the expression to a name
    (hence not use it) or execute any instructions
    when that matching is met
     */
    match dice_roll {
        3 => add_hat(),
        7 => remove_hat(),
        _ => (),
    }
}

fn add_hat() {}
fn remove_hat() {}
fn move_tiles(tiles: u8) {}
fn reroll() {}
