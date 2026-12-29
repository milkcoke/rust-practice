fn main() {
    let cent = value_in_cents(Coin::Quarter(UsState::Alabama));
    println!("cent: {}", cent);

    let dice_roll = 9;
    match dice_roll {
        3 => println!("add fancy hat"),
        7 => println!("remove fancy hat"),
        other => println!("move player: {}", other),
    }
}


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
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        },
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
