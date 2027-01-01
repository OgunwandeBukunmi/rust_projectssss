mod builtins;
mod executor;
mod parser;

use std::io::{self, Write};
use std::fs::OpenOptions;

fn main(){
    println!("Welcome to Wayne Shell!");
    println!("Type 'exit' to close the shell.");

    loop {
        print!("wayne@rust-shell> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                println!();
                break;
            }

            Ok(_) => {}

            Err(error) => {
                eprintln!("Error reading input: {}", error);
                continue;
            }
        }

        let command = input.trim();

        if command.is_empty() {
            continue;
        }

        let tokens = match parser::tokenize(command) {
            Ok(tokens) => tokens,

            Err(error) => {
                eprintln!("wayne-shell: {}", error);
                continue;
            }
        };

        if tokens.is_empty() {
            continue;
        }

        let command_name = &tokens[0];
        if tokens.len() > 2 {
                   let command_name = &tokens[0];
        if tokens.len() > 2 {
            let redirection = &tokens[tokens.len() - 2];

            if command_name == "echo" && (redirection == ">" || redirection == ">>") {
                let filename = &tokens[tokens.len() - 1];
                let content = tokens[1..tokens.len() - 2].join(" ");

                let file_result = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(redirection == ">>")
                    .truncate(redirection == ">")
                    .open(filename);

                match file_result {
                    Ok(mut file) => {
                        if let Err(e) = writeln!(file, "{}", content) {
                            eprintln!("wayne-shell: failed to write to {}: {}", filename, e);
                        }
                    }
                    Err(e) => {
                        eprintln!("wayne-shell: {}: {}", filename, e);
                    }
                }
                continue;
            }
        }

        }
       

   
         
        let args: Vec<&str> = tokens[1..]
            .iter()
            .map(|argument| argument.as_str())
            .collect();

        // Check whether this is a built-in
        if builtins::is_builtin(command_name) {
            let should_exit = builtins::execute(command_name, &args);

            if should_exit {
                break;
            }

            continue;
        }

        // Otherwise, execute an external program
        executor::execute(command_name, &args);   
        

    }

    println!("Shell terminated.");
}
