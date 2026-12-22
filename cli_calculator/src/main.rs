use std::env;
use meval;

fn main() {
    let args: Vec<String> = env::args().collect();
    

    // Prevent crashing if no command is provided
    if args.len() < 2 {
        println!("Please provide a command");
        return;
    }

    let command = &args[1];

    if command == "exp" {
        // Ensure expression exists
        if args.len() < 3 {
            println!("Please provide an expression");
            return;
        }

        let expression = &args[2];

        let result = meval::eval_str(expression).unwrap();

        println!("Result: {}", result);

    } else {
        // For normal math commands
        if args.len() < 4 {
            println!("Please provide two numbers");
            return;
        }

        let a: f64 = args[2].parse().unwrap();
        let b: f64 = args[3].parse().unwrap();

        if command == "add" {
            println!("{}", a + b);

        } else if command == "sub" {
            println!("{}", a - b);

        } else if command == "mul" {
            println!("{}", a * b);

        } else if command == "div" {
            println!("{}", a / b);

        } else {
            println!("Unknown command");
        }
    }
}