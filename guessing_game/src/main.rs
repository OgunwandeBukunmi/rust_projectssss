//import user input package
use std::io::stdin;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");
       
    let mut guess = String::new();

    stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    let guess: u32 = guess.trim().parse().expect("Please type a number!");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }

    println!("The secret number is: {secret_number}");

    let number_list = vec![1,2,3,4,5,6,7,8,9,10];

    let largest = get_largest(&number_list);

    println!("The largest number is: {}", largest);
}

fn get_largest(list: &[i32]) -> &i32 {
    let mut largest = list[0];

    for number in list {
        if number > largest {
            largest = number;
        }
    }

    &largest
}
