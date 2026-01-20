use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Welcome to the guessing game!\n");
    let secret_number = rand::random_range(1..=100);

    // Begin game loop
    loop {
        // Mut tells rust it is mutable
        let mut guess = String::new();

        println!("Please input your guess: ");

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // Need to convert string into u32 (32bit unsigned int)
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
