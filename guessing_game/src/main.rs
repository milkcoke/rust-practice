use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    // default immutable
    // mut makes it mutable
    let mut guess = String::new();

    io::stdin()
        // reference & also default immutable
        // mut makes it mutable
        .read_line(&mut guess)
        .expect("Failed to read line!");

    println!("You guessed: {guess}")
}
