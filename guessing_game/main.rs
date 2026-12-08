/*
1. make random number
2. ask user to guess the number
3. check if the guess is correct
4. give feedback to the user
5. repeat until the user guesses correctly
*/

use std::io;
use rand::random_range;

fn main() {
    let random_number = random_range(1..=10);
    
    println!("Welcome to the guessing game!");

    loop {
        println!("I am thinking of a number between 1 and 10, guess what it is!");
        let mut user_answer = String::new();
        io::stdin().read_line(&mut user_answer).expect("Failed to read line");

        let number: u32 = user_answer.trim().parse().expect("Not a valid number!");

        if number == random_number {
            println!("You guessed it!");
            break;
        } else {
            println!("Try again!");
        }
    }
}

/*
    What I learned:
    1. Ownership and borrowing in Rust
    2. How to use the rand crate to generate random numbers
*/