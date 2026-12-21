use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number!");
    let secret_number = rand::random_range(1..=100);
    println!("The secret number is {}.", secret_number);

    println!("Please input your guess.");
    // default immutable
    // mut makes it mutable
    let mut guess = String::new();

    io::stdin()
        // reference & also default immutable
        // mut makes it mutable
        .read_line(&mut guess)
        .expect("Failed to read line!");

    // shadow , type conversion allowed
    let guess: u32 = guess
        .trim()
        .parse()
        .expect("Please type a number!");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => {println!("You are right!");}
    }

    println!("You guessed: {guess}")
}
