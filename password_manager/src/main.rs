mod models;

mod password {
    pub mod generator;
}

mod storage {
    pub mod file;
}

mod commands {
    pub mod create;
    pub mod view;
}

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Please provide a command");
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "create" => {
            if args.len() < 4 {
                println!("Usage: create <name> <length>");
                return;
            }

            let name = args[2].clone();

            let length: usize = args[3]
                .parse()
                .expect("Length must be a number");

            commands::create::create(name, length);
        }

        "view" => {
            if args.len() < 3 {
                println!("Usage: view <name>");
                return;
            }

            let name = args[2].clone();

            commands::view::view(name);
        }

        _ => {
            println!("Unknown command");
        }
    }
}