use std::process::Command;

pub fn execute(command: &str, args: &[&str]) {
    let result = Command::new(command)
        .args(args)
        .status();

    match result {
        Ok(status) => {
            println!("Process exited with: {}", status);
        }

        Err(error) => {
            eprintln!("Command not found: {}", command);
            eprintln!("Details: {}", error);
        }
    }
}
