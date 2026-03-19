use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    /* this is a macro, not a function call */
    println!("=== Test Game ===");
    /* we make it mutable, because we'll possibly overwrite it with a new guess */
    let mut guess_str;
    /* random number generator */
    let secret_num = rand::thread_rng().gen_range(1..=10);

    loop {
        guess_str = String::new();
        println!("Guess a number betwen 1-10:");

        io::stdin()
            .read_line(&mut guess_str)
            .expect("Failed to read line.");

        let guess: u32 = guess_str.trim().parse().expect("Please type a number!");

        /*
         * guess.cmp(&secret_num) returns an Ordering,
         * we use match to pick between less, equal, and greater
         */
        match guess.cmp(&secret_num) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => break,
            Ordering::Greater => println!("Too big!"),
        }
    }
    guess_str = guess_str[..(guess_str.chars().count() - 1)].to_string();
    // let _ = guess_str.strip_suffix("\n");
    println!("You win!");
    /* the way they fstring is weird */
    println!("Guess: {guess_str}");
    println!("Secret: {secret_num}");
}
